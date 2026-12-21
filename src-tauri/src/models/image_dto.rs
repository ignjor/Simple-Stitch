use serde::{Deserialize, Serialize};

use crate::image_processing::edits::EditOutcome;

/// Metadatos de la imagen importada que recibe el frontend.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageSourceDto {
    pub source_id: String,
    pub file_name: String,
    pub width: u32,
    pub height: u32,
    /// Formato detectado por contenido: `png`, `jpeg` o `webp`.
    pub format: String,
    pub has_alpha_channel: bool,
    pub has_transparent_pixels: bool,
    pub file_size_bytes: u64,
    pub preview_width: u32,
    pub preview_height: u32,
}

/// Color de la paleta resultante de la cuantización.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaletteColorDto {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
    /// Píxeles visibles del resultado final que tienen exactamente este color.
    pub pixel_count: u32,
}

/// Color RGBA exacto que identifica una muestra de la paleta.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RgbaColorDto {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// Resultado de procesar la imagen con unos ajustes concretos.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessResultDto {
    pub source_id: String,
    pub request_id: u32,
    pub revision: u64,
    /// Falso si el backend descartó el resultado por ser más antiguo que otro aplicado.
    pub applied: bool,
    pub width: u32,
    pub height: u32,
    pub preview_width: u32,
    pub preview_height: u32,
    pub has_transparency: bool,
    /// Colores visibles reales del resultado final con su recuento de píxeles.
    /// Vacía si la reducción está desactivada.
    pub palette: Vec<PaletteColorDto>,
    pub color_count: u32,
}

/// Muestra de color tomada de la imagen original.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SampledColorDto {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub alpha: u8,
    pub pixel_x: u32,
    pub pixel_y: u32,
}

/// Punto de un trazo manual en coordenadas normalizadas 0..=1.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NormalizedPointDto {
    pub x: f32,
    pub y: f32,
}

/// Resultado de una operación de edición.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditResultDto {
    /// Píxeles afectados por esta operación (máscara, eliminación o unión de color).
    pub changed_pixels: u32,
    pub can_undo: bool,
    pub can_redo: bool,
}

impl From<EditOutcome> for EditResultDto {
    fn from(outcome: EditOutcome) -> Self {
        Self {
            changed_pixels: outcome.changed_pixels,
            can_undo: outcome.can_undo,
            can_redo: outcome.can_redo,
        }
    }
}
