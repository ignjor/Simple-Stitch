use thiserror::Error;

/// Errores del motor de vectorización.
///
/// Los mensajes están redactados para mostrarse directamente en la interfaz;
/// el código estable permite a la UI distinguir estados (por ejemplo, un
/// documento obsoleto frente a una edición inválida).
#[derive(Debug, Error)]
pub enum VectorError {
    #[error(
        "La reducción de colores debe estar activa en Procesamiento para vectorizar con una paleta controlada."
    )]
    ColorReductionRequired,

    #[error("Procesa la imagen antes de vectorizar.")]
    RasterResultUnavailable,

    #[error("Configuración de vectorización no válida: {0}")]
    InvalidParameters(String),

    #[error("El resultado contiene un color fuera de la paleta: {0}")]
    UnmappedColor(String),

    #[error("No se pudo vectorizar la imagen: {0}")]
    Tracing(String),

    #[error("Geometría vectorial no válida: {0}")]
    Geometry(String),

    #[error("El documento vectorial ya no está disponible. Vuelve a vectorizar.")]
    DocumentNotFound,

    #[error(
        "El resultado raster cambió desde la vectorización. Vuelve a vectorizar antes de editar."
    )]
    StaleDocument,

    #[error("Edición vectorial no válida: {0}")]
    InvalidEdit(String),
}

impl VectorError {
    /// Código estable que viaja en el DTO de error hacia el frontend.
    pub fn code(&self) -> &'static str {
        match self {
            Self::ColorReductionRequired => "color_reduction_required",
            Self::RasterResultUnavailable => "raster_result_unavailable",
            Self::InvalidParameters(_) => "invalid_vector_parameters",
            Self::UnmappedColor(_) => "unmapped_color",
            Self::Tracing(_) => "vectorization_failed",
            Self::Geometry(_) => "vector_geometry_failed",
            Self::DocumentNotFound => "vector_document_not_found",
            Self::StaleDocument => "vector_stale",
            Self::InvalidEdit(_) => "invalid_vector_edit",
        }
    }
}
