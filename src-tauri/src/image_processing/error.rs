use thiserror::Error;

/// Errores del motor de imagen.
///
/// Cada variante representa un fallo recuperable por la interfaz o una entrada
/// inválida del usuario. Los mensajes están redactados para poder mostrarse
/// directamente en la UI; el código estable se usa para trazabilidad técnica.
#[derive(Debug, Error)]
pub enum ImageProcessingError {
    #[error("No se pudo leer el archivo seleccionado.")]
    Io(#[from] std::io::Error),

    #[error("El archivo supera el tamaño máximo permitido ({max_mb} MB).")]
    FileTooLarge { max_mb: u64 },

    #[error("Extensión no admitida (.{extension}). Usa PNG, JPG/JPEG o WebP estático.")]
    UnsupportedExtension { extension: String },

    #[error(
        "El contenido detectado ({format}) no es un formato admitido. Usa PNG, JPG/JPEG o WebP estático."
    )]
    UnsupportedFormat { format: String },

    #[error(
        "El contenido del archivo no coincide con su extensión .{extension} (formato detectado: {detected})."
    )]
    ExtensionMismatch { extension: String, detected: String },

    #[error("No se pudo decodificar la imagen. El archivo está dañado o no es compatible.")]
    Decode(String),

    #[error("La imagen supera el límite de {max_dimension} px por lado.")]
    DimensionsTooLarge { max_dimension: u32 },

    #[error("La imagen supera el límite de {max_pixels} píxeles.")]
    TooManyPixels { max_pixels: u64 },

    #[error("Ajustes de imagen no válidos: {0}")]
    InvalidSettings(String),

    #[error("Muestra de color no válida: {0}")]
    InvalidSample(String),

    #[error("Edición no válida: {0}")]
    InvalidEdit(String),

    #[error("No se pudo procesar la imagen: {0}")]
    Processing(String),

    #[error("No se pudo reducir la paleta de colores: {0}")]
    Quantization(String),

    #[error("La imagen seleccionada ya no está disponible. Vuelve a importarla.")]
    SourceNotFound,
}

impl ImageProcessingError {
    /// Código estable que viaja en el DTO de error hacia el frontend.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Io(_) => "io_error",
            Self::FileTooLarge { .. } => "file_too_large",
            Self::UnsupportedExtension { .. } => "unsupported_extension",
            Self::UnsupportedFormat { .. } => "unsupported_format",
            Self::ExtensionMismatch { .. } => "extension_mismatch",
            Self::Decode(_) => "decode_failed",
            Self::DimensionsTooLarge { .. } => "dimensions_too_large",
            Self::TooManyPixels { .. } => "too_many_pixels",
            Self::InvalidSettings(_) => "invalid_settings",
            Self::InvalidSample(_) => "invalid_sample",
            Self::InvalidEdit(_) => "invalid_edit",
            Self::Processing(_) => "processing_failed",
            Self::Quantization(_) => "quantization_failed",
            Self::SourceNotFound => "source_not_found",
        }
    }
}
