//! Comandos Tauri del motor de vectorización y de su documento editable.
//!
//! Son adaptadores pequeños: validan parámetros, delegan en `VectorStore` y
//! devuelven DTOs tipados. Rust mantiene la versión autoritativa del documento
//! y valida las ediciones antes de confirmarlas.

use std::time::Instant;

use tauri::State;

use crate::image_processing::session::ImageStore;
use crate::models::error_dto::CommandErrorDto;
use crate::models::vector_dto::{
    VectorEditResultDto, VectorEnvelopeDto, VectorInputInfoDto, VectorizeParamsDto,
    VectorizeResultDto,
};
use crate::vector::edit::VectorEditOperation;
use crate::vector::error::VectorError;
use crate::vector::exact_frontend::VectorizationOptions;
use crate::vector::model::RasterToDesignTransform;
use crate::vector::store::{VectorSnapshot, VectorStore};
use crate::vector::vectorize::{VectorizeInput, summarize_raster_alpha};

fn envelope(
    source_id: &str,
    snapshot: Option<VectorSnapshot>,
    current_revision: Option<u64>,
) -> VectorEnvelopeDto {
    match snapshot {
        Some(snapshot) => VectorEnvelopeDto {
            source_id: source_id.to_string(),
            stale: current_revision != Some(snapshot.raster_revision),
            can_undo: snapshot.can_undo,
            can_redo: snapshot.can_redo,
            document: Some(snapshot.document),
            raster_revision: current_revision,
        },
        None => VectorEnvelopeDto {
            source_id: source_id.to_string(),
            document: None,
            stale: false,
            can_undo: false,
            can_redo: false,
            raster_revision: current_revision,
        },
    }
}

fn require_current_revision(images: &ImageStore, source_id: &str) -> Result<u64, CommandErrorDto> {
    images
        .current_revision(source_id)
        .ok_or_else(|| CommandErrorDto::from(VectorError::DocumentNotFound))
}

/// Indica si el resultado procesado está listo para vectorizar, con los
/// motivos legibles y el resumen de transparencia parcial.
#[tauri::command]
pub async fn inspect_vector_input(
    source_id: String,
    images: State<'_, ImageStore>,
) -> Result<VectorInputInfoDto, CommandErrorDto> {
    let current_revision = images.current_revision(&source_id);
    let mut blockers: Vec<String> = Vec::new();

    let Some((processed, _revision)) = images.processed_result(&source_id) else {
        return Ok(VectorInputInfoDto {
            ready: false,
            blockers: vec!["Procesa la imagen antes de vectorizar.".to_string()],
            raster_revision: current_revision,
            raster_width: 0,
            raster_height: 0,
            palette_color_count: 0,
            has_transparency: false,
            partial_alpha_pixels: 0,
            fully_transparent_pixels: 0,
        });
    };

    if !processed.color_reduction_enabled || processed.palette.is_empty() {
        blockers.push(
            "La reducción de colores está desactivada. Actívala en Procesamiento para preparar una paleta controlada antes de vectorizar."
                .to_string(),
        );
    }
    if processed.width == 0 || processed.height == 0 {
        blockers.push("El resultado procesado no tiene dimensiones válidas.".to_string());
    }

    let alpha = summarize_raster_alpha(&processed.image);
    Ok(VectorInputInfoDto {
        ready: blockers.is_empty(),
        blockers,
        raster_revision: current_revision,
        raster_width: processed.width,
        raster_height: processed.height,
        palette_color_count: processed.palette.len() as u32,
        has_transparency: processed.has_transparency,
        partial_alpha_pixels: alpha.partial_alpha_pixels,
        fully_transparent_pixels: alpha.transparent_pixels,
    })
}

/// Vectoriza el resultado final en memoria de Procesamiento.
#[tauri::command]
pub async fn vectorize_image(
    source_id: String,
    params: VectorizeParamsDto,
    request_id: u32,
    images: State<'_, ImageStore>,
    vectors: State<'_, VectorStore>,
) -> Result<VectorizeResultDto, CommandErrorDto> {
    let Some((processed, raster_revision)) = images.processed_result(&source_id) else {
        return Err(CommandErrorDto::from(VectorError::RasterResultUnavailable));
    };
    if !processed.color_reduction_enabled || processed.palette.is_empty() {
        return Err(CommandErrorDto::from(VectorError::ColorReductionRequired));
    }

    let transform = RasterToDesignTransform::new(
        processed.width,
        processed.height,
        params.design_width_mm,
        params.design_height_mm,
        params.hoop_id.clone(),
        params.hoop_width_mm,
        params.hoop_height_mm,
    )
    .map_err(CommandErrorDto::from)?;

    let defaults = VectorizationOptions::default();
    let options = VectorizationOptions {
        alpha_threshold: params.alpha_threshold,
        fit_mode: params.fit_mode.unwrap_or(defaults.fit_mode),
        simplify_px: params.simplify_px.unwrap_or(defaults.simplify_px),
        corner_threshold_deg: params
            .corner_threshold_deg
            .unwrap_or(defaults.corner_threshold_deg),
        ..defaults
    };
    options.validate().map_err(CommandErrorDto::from)?;

    let palette_rgba: Vec<[u8; 4]> = processed.palette.iter().map(|entry| entry.rgba).collect();

    let started = Instant::now();
    let input = VectorizeInput {
        source_id: &source_id,
        raster_revision,
        image: processed.image.as_ref(),
        palette: &palette_rgba,
        transform,
        options,
    };
    let outcome = vectors
        .vectorize(request_id, &input)
        .map_err(log_vector_error)?;

    eprintln!(
        "[vector] vectorize ok request={} applied={} colors={} components={} elapsed_ms={}",
        request_id,
        outcome.applied,
        outcome.snapshot.document.stats.color_count,
        outcome.snapshot.document.stats.component_count,
        started.elapsed().as_millis()
    );

    Ok(VectorizeResultDto {
        request_id,
        applied: outcome.applied,
        envelope: envelope(&source_id, Some(outcome.snapshot), Some(raster_revision)),
    })
}

/// Devuelve el documento vectorial vigente con su estado de obsolescencia.
#[tauri::command]
pub async fn get_vector_document(
    source_id: String,
    images: State<'_, ImageStore>,
    vectors: State<'_, VectorStore>,
) -> Result<VectorEnvelopeDto, CommandErrorDto> {
    let current_revision = images.current_revision(&source_id);
    let snapshot = vectors.snapshot(&source_id);
    Ok(envelope(&source_id, snapshot, current_revision))
}

/// Aplica una operación vectorial validada sobre el documento vigente.
#[tauri::command]
pub async fn apply_vector_edit(
    source_id: String,
    operation: VectorEditOperation,
    images: State<'_, ImageStore>,
    vectors: State<'_, VectorStore>,
) -> Result<VectorEditResultDto, CommandErrorDto> {
    let current_revision = require_current_revision(&images, &source_id)?;
    let outcome = vectors
        .apply_edit(&source_id, operation, Some(current_revision))
        .map_err(log_vector_error)?;
    Ok(VectorEditResultDto {
        changed: outcome.changed,
        envelope: envelope(&source_id, Some(outcome.snapshot), Some(current_revision)),
    })
}

/// Deshace la última operación vectorial.
#[tauri::command]
pub async fn undo_vector_edit(
    source_id: String,
    images: State<'_, ImageStore>,
    vectors: State<'_, VectorStore>,
) -> Result<VectorEditResultDto, CommandErrorDto> {
    let current_revision = require_current_revision(&images, &source_id)?;
    let outcome = vectors
        .undo(&source_id, Some(current_revision))
        .map_err(log_vector_error)?;
    Ok(VectorEditResultDto {
        changed: outcome.changed,
        envelope: envelope(&source_id, Some(outcome.snapshot), Some(current_revision)),
    })
}

/// Rehace la siguiente operación vectorial descartada por un deshacer.
#[tauri::command]
pub async fn redo_vector_edit(
    source_id: String,
    images: State<'_, ImageStore>,
    vectors: State<'_, VectorStore>,
) -> Result<VectorEditResultDto, CommandErrorDto> {
    let current_revision = require_current_revision(&images, &source_id)?;
    let outcome = vectors
        .redo(&source_id, Some(current_revision))
        .map_err(log_vector_error)?;
    Ok(VectorEditResultDto {
        changed: outcome.changed,
        envelope: envelope(&source_id, Some(outcome.snapshot), Some(current_revision)),
    })
}

/// Libera el documento vectorial y el mapa de etiquetas asociado a un origen.
#[tauri::command]
pub async fn release_vector_document(
    source_id: String,
    vectors: State<'_, VectorStore>,
) -> Result<(), CommandErrorDto> {
    vectors.remove(&source_id);
    Ok(())
}

fn log_vector_error(error: VectorError) -> CommandErrorDto {
    eprintln!("[vector] failed code={}", error.code());
    CommandErrorDto::from(error)
}
