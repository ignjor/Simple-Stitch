use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use image::RgbaImage;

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

        self.lock_images().insert(
            source_id.clone(),
            StoredImage {
                original: Arc::new(original),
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
}
