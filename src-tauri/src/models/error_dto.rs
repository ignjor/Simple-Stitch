use serde::Serialize;

use crate::image_processing::error::ImageProcessingError;

/// Error estructurado que devuelven los comandos Tauri.
///
/// `code` es estable para lógica de UI; `message` es comprensible para el
/// usuario final y nunca incluye rutas ni datos sensibles.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandErrorDto {
    pub code: String,
    pub message: String,
}

impl From<ImageProcessingError> for CommandErrorDto {
    fn from(error: ImageProcessingError) -> Self {
        Self {
            code: error.code().to_string(),
            message: error.to_string(),
        }
    }
}
