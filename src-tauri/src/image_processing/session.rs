use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use image::RgbaImage;

use crate::image_processing::color_removal::{
    ColorDeletionOperation, count_new_color_matches, validate_color_deletion,
};
use crate::image_processing::edits::{
    EditHistory, EditOutcome, HistoryStep, StrokeTool, apply_state_to_indices, apply_stroke,
};
use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::mask::{CorrectionMask, EDIT_ERASE, select_region_indices};
use crate::image_processing::pipeline::{
    ImageProcessingSettings, QuantizedBase, build_quantized_base, prepare_base_image,
};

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
    revision: u64,
    last_request_id: u32,
}

/// Instantánea de procesado coherente: base cuantizada reutilizable,
/// eliminaciones locales activas y estado del historial.
pub struct ProcessSnapshot {
    pub base: Arc<QuantizedBase>,
    pub color_deletions: Vec<ColorDeletionOperation>,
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
                revision: 0,
                last_request_id: 0,
            },
        );

        source_id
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
            let (cached, original, mask, mask_revision, color_deletions, can_undo, can_redo) = {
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
                    stored.history.color_deletions(),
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
                color_deletions,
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

    /// Elimina un color exacto de la paleta únicamente dentro del polígono.
    ///
    /// La comprobación de coincidencias se hace sobre la base cuantizada
    /// actual teniendo en cuenta eliminaciones ya activas. Si no hay píxeles
    /// coincidentes devuelve `changed_pixels = 0` y no registra historial.
    pub fn delete_color_in_selection(
        &self,
        source_id: &str,
        polygon: &[(f32, f32)],
        color: [u8; 4],
        settings: &ImageProcessingSettings,
    ) -> Result<Option<EditOutcome>, ImageProcessingError> {
        validate_color_deletion(polygon, color)?;
        settings.validate()?;
        if !settings.color_reduction.enabled {
            return Err(ImageProcessingError::InvalidEdit(
                "la reducción de colores debe estar activa para eliminar un color de la paleta"
                    .to_string(),
            ));
        }

        let operation = ColorDeletionOperation {
            polygon: polygon.to_vec(),
            color,
        };
        loop {
            let Some(snapshot) = self.process_snapshot(source_id, settings)? else {
                return Ok(None);
            };
            let matched = count_new_color_matches(
                &snapshot.base.image,
                &snapshot.color_deletions,
                &operation,
            )?;
            if matched == 0 {
                return Ok(Some(EditOutcome {
                    changed_pixels: 0,
                    can_undo: snapshot.can_undo,
                    can_redo: snapshot.can_redo,
                }));
            }
            if let Some(outcome) = self.record_color_deletion(
                source_id,
                snapshot.mask_revision,
                operation.clone(),
                matched,
            ) {
                return Ok(Some(outcome));
            }
        }
    }

    fn record_color_deletion(
        &self,
        source_id: &str,
        expected_mask_revision: u64,
        operation: ColorDeletionOperation,
        matched_pixels: u32,
    ) -> Option<EditOutcome> {
        let mut images = self.lock_images();
        let stored = images.get_mut(source_id)?;
        if stored.mask_revision != expected_mask_revision {
            return None;
        }
        stored.history.record_color_deletion(operation);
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
            Some(HistoryStep::ColorDeletion) | None => 0,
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
            Some(HistoryStep::ColorDeletion) | None => 0,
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

    /// Actualiza la vista previa del resultado si la petición es la más reciente.
    pub fn apply_result(
        &self,
        source_id: &str,
        request_id: u32,
        preview_png: Vec<u8>,
    ) -> Option<AppliedResult> {
        let mut images = self.lock_images();
        let stored = images.get_mut(source_id)?;

        if request_id >= stored.last_request_id {
            stored.last_request_id = request_id;
            stored.result_preview_png = Arc::new(preview_png);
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
mod tests {
    use super::*;

    fn sample_image() -> RgbaImage {
        RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]))
    }

    #[test]
    fn ignores_stale_preview_updates() {
        let store = ImageStore::new();
        let source_id = store.create(sample_image(), vec![1, 2, 3]);

        let newer = store
            .apply_result(&source_id, 5, vec![9])
            .expect("origen existe");
        assert!(newer.applied);
        assert_eq!(newer.revision, 1);

        let stale = store
            .apply_result(&source_id, 4, vec![0])
            .expect("origen existe");
        assert!(!stale.applied);
        assert_eq!(stale.revision, 1);

        let preview = store
            .preview(&source_id, PreviewVariant::Result)
            .expect("preview existe");
        assert_eq!(*preview, vec![9]);
    }

    #[test]
    fn original_preview_stays_immutable_after_result_updates() {
        let store = ImageStore::new();
        let source_id = store.create(sample_image(), vec![1, 2, 3]);
        let _ = store.apply_result(&source_id, 1, vec![7, 7]);
        let original_preview = store
            .preview(&source_id, PreviewVariant::Original)
            .expect("preview original");
        assert_eq!(*original_preview, vec![1, 2, 3]);
    }

    #[test]
    fn remove_releases_the_source() {
        let store = ImageStore::new();
        let source_id = store.create(sample_image(), vec![1]);
        store.remove(&source_id);
        assert!(store.original(&source_id).is_none());
    }

    fn region_image() -> RgbaImage {
        let mut image = RgbaImage::from_pixel(7, 7, image::Rgba([255, 255, 255, 255]));
        for y in 2..5 {
            for x in 2..5 {
                image.put_pixel(x, y, image::Rgba([20, 20, 20, 255]));
            }
            image.put_pixel(3, 3, image::Rgba([255, 255, 255, 255]));
        }
        image
    }

    #[test]
    fn region_selection_and_strokes_are_undoable_without_touching_original() {
        let store = ImageStore::new();
        let original = region_image();
        let snapshot = original.clone();
        let source_id = store.create(original, vec![1]);

        let selected = store
            .select_region(
                &source_id,
                3.5 / 7.0,
                3.5 / 7.0,
                &ImageProcessingSettings::default(),
            )
            .expect("consulta válida")
            .expect("origen existe");
        assert_eq!(selected.changed_pixels, 1);
        assert!(selected.can_undo);
        assert!(!selected.can_redo);

        let mask = store.snapshot(&source_id).expect("origen existe").1;
        assert_eq!(mask.state_at(3, 3), EDIT_ERASE);
        assert_eq!(
            *store.original(&source_id).expect("origen existe"),
            snapshot
        );

        let stroke = store
            .apply_stroke(
                &source_id,
                StrokeTool::Restore,
                1,
                &[(3.5 / 7.0, 3.5 / 7.0)],
            )
            .expect("trazo válido")
            .expect("origen existe");
        assert_eq!(stroke.changed_pixels, 1);
        assert!(store.undo(&source_id).expect("origen existe").can_redo);

        let mask_after_undo = store.snapshot(&source_id).expect("origen existe").1;
        assert_eq!(mask_after_undo.state_at(3, 3), EDIT_ERASE);

        let after_second_undo = store.undo(&source_id).expect("origen existe");
        assert!(!after_second_undo.can_undo);
        assert!(after_second_undo.can_redo);
        let mask_after_second_undo = store.snapshot(&source_id).expect("origen existe").1;
        assert_eq!(mask_after_second_undo.state_at(3, 3), 0);

        let redone = store.redo(&source_id).expect("origen existe");
        assert_eq!(redone.changed_pixels, 1);
        assert!(redone.can_undo);
        let mask_after_redo = store.snapshot(&source_id).expect("origen existe").1;
        assert_eq!(mask_after_redo.state_at(3, 3), EDIT_ERASE);
    }

    #[test]
    fn selecting_an_already_transparent_exterior_does_not_add_history() {
        let store = ImageStore::new();
        let source_id = store.create(region_image(), vec![1]);
        let mut settings = ImageProcessingSettings::default();
        settings.background.enabled = true;
        settings.background.sample_color = Some(crate::image_processing::pipeline::SampleColor {
            r: 255,
            g: 255,
            b: 255,
        });
        settings.background.tolerance = 0;

        let outcome = store
            .select_region(&source_id, 0.5 / 7.0, 0.5 / 7.0, &settings)
            .expect("consulta válida")
            .expect("origen existe");
        assert_eq!(outcome.changed_pixels, 0);
        assert!(!outcome.can_undo);
        assert!(!outcome.can_redo);
    }

    #[test]
    fn editing_a_missing_source_reports_none() {
        let store = ImageStore::new();
        assert!(
            store
                .select_region("missing", 0.5, 0.5, &ImageProcessingSettings::default())
                .unwrap()
                .is_none()
        );
        assert!(
            store
                .apply_stroke("missing", StrokeTool::Erase, 4, &[(0.5, 0.5)])
                .unwrap()
                .is_none()
        );
        assert!(store.undo("missing").is_none());
        assert!(store.redo("missing").is_none());
    }

    fn color_logo() -> RgbaImage {
        let mut image = RgbaImage::from_pixel(10, 8, image::Rgba([150, 150, 150, 255]));
        for y in 0..4 {
            for x in 5..10 {
                image.put_pixel(x, y, image::Rgba([20, 20, 20, 255]));
            }
        }
        for y in 4..8 {
            for x in 5..10 {
                image.put_pixel(x, y, image::Rgba([200, 40, 40, 255]));
            }
        }
        image
    }

    fn quantized_settings() -> ImageProcessingSettings {
        let mut settings = ImageProcessingSettings::default();
        settings.color_reduction.enabled = true;
        settings.color_reduction.max_colors = 3;
        settings.color_reduction.dithering = false;
        settings
    }

    fn top_half_polygon() -> Vec<(f32, f32)> {
        vec![(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.0, 0.5)]
    }

    #[test]
    fn local_color_deletion_preserves_same_color_outside_and_updates_history() {
        use crate::image_processing::pipeline::process_from_base;

        let store = ImageStore::new();
        let original = color_logo();
        let snapshot_original = original.clone();
        let source_id = store.create(original, vec![1]);
        let settings = quantized_settings();

        let base_snapshot = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .expect("origen existe");
        let target = base_snapshot.base.image.get_pixel(0, 0);
        let target_rgba = [target[0], target[1], target[2], target[3]];
        assert_eq!(
            *base_snapshot.base.image.get_pixel(0, 6),
            *target,
            "el mismo color debe aparecer fuera del lazo"
        );
        let total_target_count = base_snapshot
            .base
            .image
            .pixels()
            .filter(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]] == target_rgba)
            .count();
        let top_target_count = base_snapshot
            .base
            .image
            .pixels()
            .take(10 * 4)
            .filter(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]] == target_rgba)
            .count();
        assert!(top_target_count > 0);
        assert!(total_target_count > top_target_count);

        let outcome = store
            .delete_color_in_selection(&source_id, &top_half_polygon(), target_rgba, &settings)
            .unwrap()
            .expect("origen existe");
        assert_eq!(outcome.changed_pixels as usize, top_target_count);
        assert!(outcome.can_undo);
        assert!(!outcome.can_redo);

        let after = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .expect("origen existe");
        assert_eq!(after.color_deletions.len(), 1);
        let processed = process_from_base(&after.base, &settings, &after.color_deletions).unwrap();
        assert_eq!(processed.image.get_pixel(0, 0)[3], 0);
        assert_eq!(processed.image.get_pixel(0, 6)[3], 255);
        assert_eq!(
            processed
                .palette
                .iter()
                .find(|entry| entry.rgba == target_rgba)
                .map(|entry| entry.pixel_count),
            Some((total_target_count - top_target_count) as u32)
        );
        assert_eq!(*store.original(&source_id).unwrap(), snapshot_original);

        // Un color que no existe dentro del lazo no añade historial.
        let absent = base_snapshot.base.image.get_pixel(9, 7);
        let absent_rgba = [absent[0], absent[1], absent[2], absent[3]];
        let no_match = store
            .delete_color_in_selection(&source_id, &top_half_polygon(), absent_rgba, &settings)
            .unwrap()
            .expect("origen existe");
        assert_eq!(no_match.changed_pixels, 0);
        let after_no_match = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .expect("origen existe");
        assert_eq!(after_no_match.color_deletions.len(), 1);

        // Deshacer restaura los píxeles del lazo y rehacer los vuelve a eliminar.
        let undone = store.undo(&source_id).expect("origen existe");
        assert_eq!(undone.changed_pixels, 0);
        assert!(!undone.can_undo);
        assert!(undone.can_redo);
        let after_undo = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .expect("origen existe");
        assert!(after_undo.color_deletions.is_empty());
        let restored =
            process_from_base(&after_undo.base, &settings, &after_undo.color_deletions).unwrap();
        assert_eq!(restored.image, after_undo.base.image);

        let redone = store.redo(&source_id).expect("origen existe");
        assert!(redone.can_undo);
        assert!(!redone.can_redo);
        let after_redo = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .expect("origen existe");
        assert_eq!(after_redo.color_deletions.len(), 1);
        let removed_again =
            process_from_base(&after_redo.base, &settings, &after_redo.color_deletions).unwrap();
        assert_eq!(removed_again.image.get_pixel(0, 0)[3], 0);
    }

    #[test]
    fn base_cache_is_reused_for_color_deletions_and_invalidated_by_mask_edits() {
        let store = ImageStore::new();
        let source_id = store.create(color_logo(), vec![1]);
        let settings = quantized_settings();

        let first = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .unwrap();
        let second = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .unwrap();
        assert!(Arc::ptr_eq(&first.base, &second.base));

        store
            .apply_stroke(&source_id, StrokeTool::Erase, 2, &[(0.05, 0.05)])
            .unwrap();
        let after_stroke = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .unwrap();
        assert!(!Arc::ptr_eq(&first.base, &after_stroke.base));

        let target = after_stroke.base.image.get_pixel(9, 1);
        let target_rgba = [target[0], target[1], target[2], target[3]];
        let deleted = store
            .delete_color_in_selection(&source_id, &top_half_polygon(), target_rgba, &settings)
            .unwrap()
            .unwrap();
        assert!(deleted.changed_pixels > 0);
        let after_color = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .unwrap();
        assert!(Arc::ptr_eq(&after_stroke.base, &after_color.base));
    }

    #[test]
    fn color_deletion_undo_redo_keeps_chronology_with_mask_strokes() {
        let store = ImageStore::new();
        let source_id = store.create(color_logo(), vec![1]);
        let settings = quantized_settings();

        store
            .apply_stroke(&source_id, StrokeTool::Erase, 2, &[(0.05, 0.05)])
            .unwrap();
        let base = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .unwrap();
        let target = base.base.image.get_pixel(9, 1);
        let target_rgba = [target[0], target[1], target[2], target[3]];
        let deleted = store
            .delete_color_in_selection(&source_id, &top_half_polygon(), target_rgba, &settings)
            .unwrap()
            .unwrap();
        assert!(deleted.changed_pixels > 0);

        let undo_color = store.undo(&source_id).unwrap();
        assert!(undo_color.can_undo);
        assert!(undo_color.can_redo);
        let mask_after_undo_color = store.snapshot(&source_id).unwrap().1;
        assert_eq!(mask_after_undo_color.state_at(0, 0), EDIT_ERASE);
        let snapshot = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .unwrap();
        assert!(snapshot.color_deletions.is_empty());

        let undo_stroke = store.undo(&source_id).unwrap();
        assert!(!undo_stroke.can_undo);
        assert_eq!(undo_stroke.changed_pixels, 1);
        let mask_restored = store.snapshot(&source_id).unwrap().1;
        assert_eq!(mask_restored.state_at(0, 0), 0);

        store.redo(&source_id).unwrap();
        assert_eq!(
            store.snapshot(&source_id).unwrap().1.state_at(0, 0),
            EDIT_ERASE
        );
        store.redo(&source_id).unwrap();
        let final_snapshot = store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .unwrap();
        assert_eq!(final_snapshot.color_deletions.len(), 1);
        assert_eq!(final_snapshot.color_deletions[0].color, target_rgba);
    }

    #[test]
    fn color_deletion_requires_active_color_reduction() {
        let store = ImageStore::new();
        let source_id = store.create(color_logo(), vec![1]);
        let error = store
            .delete_color_in_selection(
                &source_id,
                &top_half_polygon(),
                [150, 150, 150, 255],
                &ImageProcessingSettings::default(),
            )
            .unwrap_err();
        assert_eq!(error.code(), "invalid_edit");
    }
}
