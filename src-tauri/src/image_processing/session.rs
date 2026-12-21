use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use image::RgbaImage;

use crate::image_processing::color_removal::{
    ColorDeletionOperation, ColorMergeOperation, ColorOperation, count_new_color_operation,
    validate_color_operation,
};
use crate::image_processing::edits::{
    EditHistory, EditOutcome, HistoryStep, StrokeTool, apply_state_to_indices, apply_stroke,
};
use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::mask::{CorrectionMask, EDIT_ERASE, select_region_indices};
use crate::image_processing::pipeline::{
    ImageProcessingSettings, QuantizedBase, build_quantized_base, prepare_base_image,
};
use crate::image_processing::quantize::PaletteEntry;

/// Resultado procesado completo a resolución original que se conserva en
/// memoria para la vectorización y para detectar revisiones obsoletas.
pub struct ProcessedResultSnapshot {
    pub image: Arc<RgbaImage>,
    pub palette: Arc<Vec<PaletteEntry>>,
    pub color_reduction_enabled: bool,
    pub has_transparency: bool,
    pub width: u32,
    pub height: u32,
}

/// Variante de vista previa servida al WebView.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewVariant {
    Original,
    Result,
}

/// Resultado de intentar aplicar una vista previa procesada.
pub struct AppliedResult {
    pub applied: bool,
    pub revision: u64,
}

struct BaseCacheEntry {
    settings: ImageProcessingSettings,
    mask_revision: u64,
    base: Arc<QuantizedBase>,
}

struct StoredImage {
    original: Arc<RgbaImage>,
    /// Máscara de correcciones manuales; se clona solo si otra petición de
    /// procesado mantiene una instantánea simultánea (`Arc::make_mut`).
    mask: Arc<CorrectionMask>,
    /// Cambia solo cuando la máscara se modifica; invalida la caché base.
    mask_revision: u64,
    history: EditHistory,
    /// Resultado cuantizado base separado de las eliminaciones locales.
    base_cache: Option<BaseCacheEntry>,
    original_preview_png: Arc<Vec<u8>>,
    result_preview_png: Arc<Vec<u8>>,
    /// Resultado final a resolución completa tras todas las operaciones.
    processed_result: Option<Arc<ProcessedResultSnapshot>>,
    revision: u64,
    last_request_id: u32,
}

/// Instantánea de procesado coherente: base cuantizada reutilizable,
/// operaciones locales de color activas y estado del historial.
pub struct ProcessSnapshot {
    pub base: Arc<QuantizedBase>,
    pub color_operations: Vec<ColorOperation>,
    pub mask_revision: u64,
    pub can_undo: bool,
    pub can_redo: bool,
}

fn mark_mask_changed(stored: &mut StoredImage) {
    stored.mask_revision = stored.mask_revision.wrapping_add(1);
    stored.base_cache = None;
}

/// Almacén en memoria de las imágenes importadas durante la sesión.
///
/// Conserva la imagen original inmutable y las previsualizaciones PNG en
/// memoria para servirlas por el protocolo local sin exponer rutas del sistema
/// de archivos. Las respuestas de procesamiento con un `request_id` anterior al
/// último aplicado se rechazan para no reemplazar una vista previa reciente con
/// un resultado obsoleto.
pub struct ImageStore {
    next_id: AtomicU64,
    images: Mutex<HashMap<String, StoredImage>>,
}

impl ImageStore {
    pub fn new() -> Self {
        Self {
            next_id: AtomicU64::new(1),
            images: Mutex::new(HashMap::new()),
        }
    }

    fn lock_images(&self) -> MutexGuard<'_, HashMap<String, StoredImage>> {
        self.images
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Registra una imagen importada y devuelve su identificador de sesión.
    pub fn create(&self, original: RgbaImage, preview_png: Vec<u8>) -> String {
        let counter = self.next_id.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let source_id = format!("img-{nanos:x}-{counter:x}");
        let preview = Arc::new(preview_png);
        let mask = CorrectionMask::new(original.width(), original.height());

        self.lock_images().insert(
            source_id.clone(),
            StoredImage {
                original: Arc::new(original),
                mask: Arc::new(mask),
                mask_revision: 0,
                history: EditHistory::new(),
                base_cache: None,
                original_preview_png: Arc::clone(&preview),
                result_preview_png: preview,
                processed_result: None,
                revision: 0,
                last_request_id: 0,
            },
        );

        source_id
    }

    /// Revisión actual del resultado procesado de un origen.
    pub fn current_revision(&self, source_id: &str) -> Option<u64> {
        self.lock_images()
            .get(source_id)
            .map(|stored| stored.revision)
    }

    /// Resultado procesado completo en memoria y su revisión.
    pub fn processed_result(&self, source_id: &str) -> Option<(Arc<ProcessedResultSnapshot>, u64)> {
        self.lock_images().get(source_id).and_then(|stored| {
            stored
                .processed_result
                .as_ref()
                .map(|result| (Arc::clone(result), stored.revision))
        })
    }

    /// Devuelve la imagen original inmutable, compartida por `Arc`.
    pub fn original(&self, source_id: &str) -> Option<Arc<RgbaImage>> {
        self.lock_images()
            .get(source_id)
            .map(|stored| Arc::clone(&stored.original))
    }

    /// Devuelve una instantánea coherente de original y máscara para procesar.
    #[cfg(test)]
    pub fn snapshot(&self, source_id: &str) -> Option<(Arc<RgbaImage>, Arc<CorrectionMask>)> {
        self.lock_images()
            .get(source_id)
            .map(|stored| (Arc::clone(&stored.original), Arc::clone(&stored.mask)))
    }

    /// Obtiene la base cuantizada reutilizable y las eliminaciones locales
    /// activas. Si la caché no es válida se construye fuera del bloqueo y solo
    /// se guarda si la máscara no cambió mientras tanto.
    pub fn process_snapshot(
        &self,
        source_id: &str,
        settings: &ImageProcessingSettings,
    ) -> Result<Option<ProcessSnapshot>, ImageProcessingError> {
        loop {
            let (cached, original, mask, mask_revision, color_operations, can_undo, can_redo) = {
                let images = self.lock_images();
                let Some(stored) = images.get(source_id) else {
                    return Ok(None);
                };
                let cached = stored
                    .base_cache
                    .as_ref()
                    .filter(|entry| {
                        entry.mask_revision == stored.mask_revision && entry.settings == *settings
                    })
                    .map(|entry| Arc::clone(&entry.base));
                (
                    cached,
                    Arc::clone(&stored.original),
                    Arc::clone(&stored.mask),
                    stored.mask_revision,
                    stored.history.color_operations(),
                    stored.history.can_undo(),
                    stored.history.can_redo(),
                )
            };

            let base = match cached {
                Some(base) => base,
                None => {
                    let built = Arc::new(build_quantized_base(&original, settings, Some(&mask))?);
                    let stored_now = {
                        let mut images = self.lock_images();
                        let Some(stored) = images.get_mut(source_id) else {
                            return Ok(None);
                        };
                        if stored.mask_revision == mask_revision {
                            stored.base_cache = Some(BaseCacheEntry {
                                settings: settings.clone(),
                                mask_revision,
                                base: Arc::clone(&built),
                            });
                            true
                        } else {
                            false
                        }
                    };
                    if !stored_now {
                        continue;
                    }
                    built
                }
            };

            return Ok(Some(ProcessSnapshot {
                base,
                color_operations,
                mask_revision,
                can_undo,
                can_redo,
            }));
        }
    }

    /// Elimina la región conectada seleccionada por semilla y la registra en
    /// el historial. La región se calcula sobre la imagen base visible (fondo
    /// exterior y máscara ya aplicados), por lo que hacer clic sobre una zona
    /// transparente no elimina nada nuevo.
    pub fn select_region(
        &self,
        source_id: &str,
        normalized_x: f32,
        normalized_y: f32,
        settings: &ImageProcessingSettings,
    ) -> Result<Option<EditOutcome>, ImageProcessingError> {
        let mut images = self.lock_images();
        let Some(stored) = images.get_mut(source_id) else {
            return Ok(None);
        };
        let working = prepare_base_image(&stored.original, settings, Some(&stored.mask))?;
        let indices = select_region_indices(
            &working,
            normalized_x,
            normalized_y,
            settings.background.tolerance,
        )?;
        let mask = Arc::make_mut(&mut stored.mask);
        let changes = apply_state_to_indices(mask, &indices, EDIT_ERASE);
        let changed_pixels = changes.len() as u32;
        stored.history.record(changes);
        if changed_pixels > 0 {
            mark_mask_changed(stored);
        }
        Ok(Some(EditOutcome {
            changed_pixels,
            can_undo: stored.history.can_undo(),
            can_redo: stored.history.can_redo(),
        }))
    }

    /// Aplica un trazo de goma o restauración y lo registra en el historial.
    pub fn apply_stroke(
        &self,
        source_id: &str,
        tool: StrokeTool,
        brush_size: u32,
        points: &[(f32, f32)],
    ) -> Result<Option<EditOutcome>, ImageProcessingError> {
        let mut images = self.lock_images();
        let Some(stored) = images.get_mut(source_id) else {
            return Ok(None);
        };
        let mask = Arc::make_mut(&mut stored.mask);
        let changes = apply_stroke(mask, tool, brush_size, points)?;
        let changed_pixels = changes.len() as u32;
        stored.history.record(changes);
        if changed_pixels > 0 {
            mark_mask_changed(stored);
        }
        Ok(Some(EditOutcome {
            changed_pixels,
            can_undo: stored.history.can_undo(),
            can_redo: stored.history.can_redo(),
        }))
    }

    /// Elimina uno o varios colores exactos de la paleta únicamente dentro del
    /// polígono. Toda la selección se registra como un único paso atómico.
    ///
    /// La comprobación de coincidencias se hace sobre la base cuantizada
    /// actual teniendo en cuenta las operaciones de color ya activas. Si no hay
    /// píxeles coincidentes devuelve `changed_pixels = 0` y no registra
    /// historial.
    pub fn delete_colors_in_selection(
        &self,
        source_id: &str,
        polygon: &[(f32, f32)],
        colors: &[[u8; 4]],
        settings: &ImageProcessingSettings,
    ) -> Result<Option<EditOutcome>, ImageProcessingError> {
        let operation = ColorOperation::Deletion(ColorDeletionOperation {
            polygon: polygon.to_vec(),
            colors: colors.to_vec(),
        });
        self.apply_color_operation(source_id, settings, operation)
    }

    /// Convierte el color de origen en el color de destino exacto únicamente
    /// dentro del polígono, como una única operación semántica del historial.
    pub fn merge_colors_in_selection(
        &self,
        source_id: &str,
        polygon: &[(f32, f32)],
        source: [u8; 4],
        target: [u8; 4],
        settings: &ImageProcessingSettings,
    ) -> Result<Option<EditOutcome>, ImageProcessingError> {
        let operation = ColorOperation::Merge(ColorMergeOperation {
            polygon: polygon.to_vec(),
            source,
            target,
        });
        self.apply_color_operation(source_id, settings, operation)
    }

    fn apply_color_operation(
        &self,
        source_id: &str,
        settings: &ImageProcessingSettings,
        operation: ColorOperation,
    ) -> Result<Option<EditOutcome>, ImageProcessingError> {
        validate_color_operation(&operation)?;
        settings.validate()?;
        if !settings.color_reduction.enabled {
            return Err(ImageProcessingError::InvalidEdit(
                "la reducción de colores debe estar activa para operar sobre la paleta".to_string(),
            ));
        }

        loop {
            let Some(snapshot) = self.process_snapshot(source_id, settings)? else {
                return Ok(None);
            };
            let matched = count_new_color_operation(
                &snapshot.base.image,
                &snapshot.base.palette,
                &snapshot.color_operations,
                &operation,
            )?;
            if matched == 0 {
                return Ok(Some(EditOutcome {
                    changed_pixels: 0,
                    can_undo: snapshot.can_undo,
                    can_redo: snapshot.can_redo,
                }));
            }
            if let Some(outcome) = self.record_color_operation(
                source_id,
                snapshot.mask_revision,
                operation.clone(),
                matched,
            ) {
                return Ok(Some(outcome));
            }
        }
    }

    fn record_color_operation(
        &self,
        source_id: &str,
        expected_mask_revision: u64,
        operation: ColorOperation,
        matched_pixels: u32,
    ) -> Option<EditOutcome> {
        let mut images = self.lock_images();
        let stored = images.get_mut(source_id)?;
        if stored.mask_revision != expected_mask_revision {
            return None;
        }
        stored.history.record_color_operation(operation);
        Some(EditOutcome {
            changed_pixels: matched_pixels,
            can_undo: stored.history.can_undo(),
            can_redo: stored.history.can_redo(),
        })
    }

    /// Deshace la última edición registrada.
    pub fn undo(&self, source_id: &str) -> Option<EditOutcome> {
        let mut images = self.lock_images();
        let stored = images.get_mut(source_id)?;
        let step = if stored.history.can_undo() {
            let mask = Arc::make_mut(&mut stored.mask);
            stored.history.undo(mask)
        } else {
            None
        };
        let changed_pixels = match step {
            Some(HistoryStep::Mask { changed_pixels }) => {
                if changed_pixels > 0 {
                    mark_mask_changed(stored);
                }
                changed_pixels
            }
            Some(HistoryStep::Color) | None => 0,
        };
        Some(EditOutcome {
            changed_pixels,
            can_undo: stored.history.can_undo(),
            can_redo: stored.history.can_redo(),
        })
    }

    /// Rehace la siguiente edición descartada por un deshacer.
    pub fn redo(&self, source_id: &str) -> Option<EditOutcome> {
        let mut images = self.lock_images();
        let stored = images.get_mut(source_id)?;
        let step = if stored.history.can_redo() {
            let mask = Arc::make_mut(&mut stored.mask);
            stored.history.redo(mask)
        } else {
            None
        };
        let changed_pixels = match step {
            Some(HistoryStep::Mask { changed_pixels }) => {
                if changed_pixels > 0 {
                    mark_mask_changed(stored);
                }
                changed_pixels
            }
            Some(HistoryStep::Color) | None => 0,
        };
        Some(EditOutcome {
            changed_pixels,
            can_undo: stored.history.can_undo(),
            can_redo: stored.history.can_redo(),
        })
    }

    /// Devuelve los bytes PNG de la vista previa solicitada.
    pub fn preview(&self, source_id: &str, variant: PreviewVariant) -> Option<Arc<Vec<u8>>> {
        self.lock_images()
            .get(source_id)
            .map(|stored| match variant {
                PreviewVariant::Original => Arc::clone(&stored.original_preview_png),
                PreviewVariant::Result => Arc::clone(&stored.result_preview_png),
            })
    }

    /// Actualiza la vista previa y el resultado completo si la petición es la
    /// más reciente. Un resultado obsoleto no reemplaza nada.
    pub fn apply_result(
        &self,
        source_id: &str,
        request_id: u32,
        preview_png: Vec<u8>,
        processed_result: Option<ProcessedResultSnapshot>,
    ) -> Option<AppliedResult> {
        let mut images = self.lock_images();
        let stored = images.get_mut(source_id)?;

        if request_id >= stored.last_request_id {
            stored.last_request_id = request_id;
            stored.result_preview_png = Arc::new(preview_png);
            if let Some(result) = processed_result {
                stored.processed_result = Some(Arc::new(result));
            }
            stored.revision = stored.revision.saturating_add(1);
            Some(AppliedResult {
                applied: true,
                revision: stored.revision,
            })
        } else {
            Some(AppliedResult {
                applied: false,
                revision: stored.revision,
            })
        }
    }

    /// Libera la memoria asociada a una imagen.
    pub fn remove(&self, source_id: &str) {
        self.lock_images().remove(source_id);
    }
}

impl Default for ImageStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
