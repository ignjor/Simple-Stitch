use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use image::RgbaImage;

use crate::image_processing::edits::{
    EditHistory, EditOutcome, StrokeTool, apply_state_to_indices, apply_stroke,
};
use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::mask::{CorrectionMask, EDIT_ERASE, select_region_indices};
use crate::image_processing::pipeline::{ImageProcessingSettings, prepare_base_image};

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

struct StoredImage {
    original: Arc<RgbaImage>,
    /// Máscara de correcciones manuales; se clona solo si otra petición de
    /// procesado mantiene una instantánea simultánea (`Arc::make_mut`).
    mask: Arc<CorrectionMask>,
    history: EditHistory,
    original_preview_png: Arc<Vec<u8>>,
    result_preview_png: Arc<Vec<u8>>,
    revision: u64,
    last_request_id: u32,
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
                history: EditHistory::new(),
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
    pub fn snapshot(&self, source_id: &str) -> Option<(Arc<RgbaImage>, Arc<CorrectionMask>)> {
        self.lock_images()
            .get(source_id)
            .map(|stored| (Arc::clone(&stored.original), Arc::clone(&stored.mask)))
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
        Ok(Some(EditOutcome {
            changed_pixels,
            can_undo: stored.history.can_undo(),
            can_redo: stored.history.can_redo(),
        }))
    }

    /// Deshace la última edición registrada.
    pub fn undo(&self, source_id: &str) -> Option<EditOutcome> {
        let mut images = self.lock_images();
        let stored = images.get_mut(source_id)?;
        let changed_pixels = if stored.history.can_undo() {
            let mask = Arc::make_mut(&mut stored.mask);
            stored.history.undo(mask)
        } else {
            0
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
        let changed_pixels = if stored.history.can_redo() {
            let mask = Arc::make_mut(&mut stored.mask);
            stored.history.redo(mask)
        } else {
            0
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
}
