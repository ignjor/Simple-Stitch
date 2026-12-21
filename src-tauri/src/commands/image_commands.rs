use std::path::Path;
use std::time::Instant;

use tauri::State;

use crate::image_processing::background::sample_color_at;
use crate::image_processing::decode::load_image_file;
use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::pipeline::{
    ImageProcessingSettings, process_image as run_image_pipeline,
};
use crate::image_processing::preview::{PREVIEW_MAX_DIMENSION, build_preview};
use crate::image_processing::session::ImageStore;
use crate::models::error_dto::CommandErrorDto;
use crate::models::image_dto::{
    ImageSourceDto, PaletteColorDto, ProcessResultDto, SampledColorDto,
};

/// Inspecciona, valida y decodifica una imagen seleccionada por el usuario.
///
/// La ruta procede del diálogo nativo de Tauri. El comando valida extensión,
/// tamaño, formato real y dimensiones antes de decodificar, guarda el original
/// inmutable en memoria y devuelve los metadatos junto con una vista previa
/// reducida servida por el protocolo local.
#[tauri::command]
pub fn inspect_image(
    path: String,
    store: State<'_, ImageStore>,
) -> Result<ImageSourceDto, CommandErrorDto> {
    let loaded = load_image_file(Path::new(&path)).map_err(log_and_convert)?;
    let decoded = loaded.decoded;

    let preview =
        build_preview(&decoded.pixels, PREVIEW_MAX_DIMENSION).map_err(CommandErrorDto::from)?;
    let preview_width = preview.width;
    let preview_height = preview.height;
    let source_id = store.create(decoded.pixels, preview.png);

    eprintln!(
        "[image] import ok format={} width={} height={} bytes={} alpha_channel={} transparent_pixels={}",
        decoded.format.as_str(),
        decoded.width,
        decoded.height,
        loaded.file_size_bytes,
        decoded.has_alpha_channel,
        decoded.has_transparent_pixels
    );

    Ok(ImageSourceDto {
        source_id,
        file_name: loaded.file_name,
        width: decoded.width,
        height: decoded.height,
        format: decoded.format.as_str().to_string(),
        has_alpha_channel: decoded.has_alpha_channel,
        has_transparent_pixels: decoded.has_transparent_pixels,
        file_size_bytes: loaded.file_size_bytes,
        preview_width,
        preview_height,
    })
}

/// Procesa la copia derivada de la imagen original con los ajustes indicados.
///
/// El identificador de petición permite descartar respuestas obsoletas: si el
/// backend ya aplicó una petición más reciente, la vista previa no se
/// sobrescribe y la respuesta devuelve `applied = false`.
#[tauri::command]
pub fn process_image(
    source_id: String,
    settings: ImageProcessingSettings,
    request_id: u32,
    store: State<'_, ImageStore>,
) -> Result<ProcessResultDto, CommandErrorDto> {
    let original = store
        .original(&source_id)
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;

    let started = Instant::now();
    let processed = run_image_pipeline(&original, &settings).map_err(|error| {
        eprintln!("[image] process failed code={}", error.code());
        CommandErrorDto::from(error)
    })?;

    let preview =
        build_preview(&processed.image, PREVIEW_MAX_DIMENSION).map_err(CommandErrorDto::from)?;
    let preview_width = preview.width;
    let preview_height = preview.height;

    let applied = store
        .apply_result(&source_id, request_id, preview.png)
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;

    let palette: Vec<PaletteColorDto> = processed
        .palette
        .iter()
        .filter(|entry| entry[3] > 0)
        .map(|entry| PaletteColorDto {
            r: entry[0],
            g: entry[1],
            b: entry[2],
            a: entry[3],
        })
        .collect();

    eprintln!(
        "[image] process ok request={} applied={} visible_colors={} elapsed_ms={}",
        request_id,
        applied.applied,
        processed.visible_color_count,
        started.elapsed().as_millis()
    );

    Ok(ProcessResultDto {
        source_id,
        request_id,
        revision: applied.revision,
        applied: applied.applied,
        width: original.width(),
        height: original.height(),
        preview_width,
        preview_height,
        has_transparency: processed.has_transparency,
        palette,
        color_count: processed.visible_color_count,
    })
}

/// Toma una muestra de color de la imagen original en coordenadas normalizadas.
#[tauri::command]
pub fn sample_image_color(
    source_id: String,
    normalized_x: f32,
    normalized_y: f32,
    store: State<'_, ImageStore>,
) -> Result<SampledColorDto, CommandErrorDto> {
    let original = store
        .original(&source_id)
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;
    let sample =
        sample_color_at(&original, normalized_x, normalized_y).map_err(CommandErrorDto::from)?;

    Ok(SampledColorDto {
        r: sample.r,
        g: sample.g,
        b: sample.b,
        alpha: sample.alpha,
        pixel_x: sample.pixel_x,
        pixel_y: sample.pixel_y,
    })
}

/// Libera la memoria asociada a una imagen importada.
#[tauri::command]
pub fn release_image(
    source_id: String,
    store: State<'_, ImageStore>,
) -> Result<(), CommandErrorDto> {
    store.remove(&source_id);
    Ok(())
}

fn log_and_convert(error: ImageProcessingError) -> CommandErrorDto {
    eprintln!("[image] import failed code={}", error.code());
    CommandErrorDto::from(error)
}
