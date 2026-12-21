use serde::{Deserialize, Serialize};

use crate::vector::exact_frontend::FitModeChoice;
use crate::vector::model::VectorDocument;

/// Parámetros con los que el frontend solicita una vectorización.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorizeParamsDto {
    /// Umbral de alfa (1..=255) para incluir píxeles semitransparentes.
    #[serde(default = "default_alpha_threshold")]
    pub alpha_threshold: u8,
    #[serde(default)]
    pub hoop_id: Option<String>,
    #[serde(default)]
    pub hoop_width_mm: Option<f64>,
    #[serde(default)]
    pub hoop_height_mm: Option<f64>,
    pub design_width_mm: f64,
    pub design_height_mm: f64,
    #[serde(default)]
    pub fit_mode: Option<FitModeChoice>,
    #[serde(default)]
    pub simplify_px: Option<f64>,
    #[serde(default)]
    pub corner_threshold_deg: Option<i32>,
}

fn default_alpha_threshold() -> u8 {
    128
}

/// Documento vectorial vigente o ausente con su estado de obsolescencia.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorEnvelopeDto {
    pub source_id: String,
    pub document: Option<VectorDocument>,
    /// Verdadero si el resultado raster cambió desde la vectorización.
    pub stale: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    /// Revisión actual del resultado raster (puede ser anterior a la impresa).
    pub raster_revision: Option<u64>,
}

/// Resultado de una solicitud de vectorización.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorizeResultDto {
    pub request_id: u32,
    /// Falso si la respuesta se descartó por existir una petición más reciente.
    pub applied: bool,
    #[serde(flatten)]
    pub envelope: VectorEnvelopeDto,
}

/// Resultado de una edición, deshacer o rehacer vectorial.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorEditResultDto {
    pub changed: bool,
    #[serde(flatten)]
    pub envelope: VectorEnvelopeDto,
}

/// Disponibilidad del resultado procesado para vectorizar.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorInputInfoDto {
    pub ready: bool,
    /// Motivos legibles que impiden vectorizar ahora mismo.
    pub blockers: Vec<String>,
    pub raster_revision: Option<u64>,
    pub raster_width: u32,
    pub raster_height: u32,
    pub palette_color_count: u32,
    pub has_transparency: bool,
    /// Píxeles con `0 < alfa < 255` en el resultado procesado.
    pub partial_alpha_pixels: u32,
    pub fully_transparent_pixels: u32,
}
