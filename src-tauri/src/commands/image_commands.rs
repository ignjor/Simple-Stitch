use std::path::Path;
use std::time::Instant;

use std::sync::Arc;

use tauri::State;

use crate::image_processing::background::sample_color_at;
use crate::image_processing::decode::load_image_file;
use crate::image_processing::edits::StrokeTool;
use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::pipeline::{
    ImageProcessingSettings, process_from_base as run_image_pipeline_from_base,
};
use crate::image_processing::preview::{
    PREVIEW_MAX_DIMENSION, PreviewResampling, build_preview, build_preview_with,
};
use crate::image_processing::session::{ImageStore, ProcessedResultSnapshot};
use crate::models::error_dto::CommandErrorDto;
use crate::models::image_dto::{
    EditResultDto, ImageSourceDto, NormalizedPointDto, PaletteColorDto, ProcessResultDto,
    RgbaColorDto, SampledColorDto,
};

/// Inspecciona, valida y decodifica una imagen seleccionada por el usuario.
///
/// La ruta procede del diálogo nativo de Tauri. El comando valida extensión,
/// tamaño, formato real y dimensiones antes de decodificar, guarda el original
/// inmutable en memoria y devuelve los metadatos junto con una vista previa
/// reducida servida por el protocolo local.
#[tauri::command]
pub async fn inspect_image(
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
pub async fn process_image(
    source_id: String,
    settings: ImageProcessingSettings,
    request_id: u32,
    store: State<'_, ImageStore>,
) -> Result<ProcessResultDto, CommandErrorDto> {
    let snapshot = store
        .process_snapshot(&source_id, &settings)
        .map_err(|error| {
            eprintln!("[image] process failed code={}", error.code());
            CommandErrorDto::from(error)
        })?
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;

    let started = Instant::now();
    let processed =
        run_image_pipeline_from_base(&snapshot.base, &settings, &snapshot.color_operations)
            .map_err(|error| {
                eprintln!("[image] process failed code={}", error.code());
                CommandErrorDto::from(error)
            })?;

    // Una imagen cuantizada se reduce con vecino más cercano para que la vista
    // previa conserve exactamente los colores de la paleta del resultado real,
    // sin tonos intermedios introducidos por interpolación.
    let preview = build_result_preview(&processed.image, settings.color_reduction.enabled)
        .map_err(CommandErrorDto::from)?;
    let preview_width = preview.width;
    let preview_height = preview.height;

    let palette: Vec<PaletteColorDto> = processed
        .palette
        .iter()
        .map(|entry| PaletteColorDto {
            r: entry.rgba[0],
            g: entry.rgba[1],
            b: entry.rgba[2],
            a: entry.rgba[3],
            pixel_count: entry.pixel_count,
        })
        .collect();
    let visible_color_count = processed.visible_color_count;
    let has_transparency = processed.has_transparency;
    let processed_snapshot = ProcessedResultSnapshot {
        image: Arc::new(processed.image),
        palette: Arc::new(processed.palette),
        color_reduction_enabled: settings.color_reduction.enabled,
        has_transparency,
        width: snapshot.base.image.width(),
        height: snapshot.base.image.height(),
    };

    let applied = store
        .apply_result(
            &source_id,
            request_id,
            preview.png,
            Some(processed_snapshot),
        )
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;

    eprintln!(
        "[image] process ok request={} applied={} visible_colors={} elapsed_ms={}",
        request_id,
        applied.applied,
        visible_color_count,
        started.elapsed().as_millis()
    );

    Ok(ProcessResultDto {
        source_id,
        request_id,
        revision: applied.revision,
        applied: applied.applied,
        width: snapshot.base.image.width(),
        height: snapshot.base.image.height(),
        preview_width,
        preview_height,
        has_transparency,
        palette,
        color_count: visible_color_count,
    })
}

/// Toma una muestra de color de la imagen original en coordenadas normalizadas.
#[tauri::command]
pub async fn sample_image_color(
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

/// Selecciona y elimina la región conectada a un clic mediante semilla y
/// tolerancia de color. Las selecciones se acumulan en la máscara del origen.
#[tauri::command]
pub async fn select_region(
    source_id: String,
    normalized_x: f32,
    normalized_y: f32,
    settings: ImageProcessingSettings,
    store: State<'_, ImageStore>,
) -> Result<EditResultDto, CommandErrorDto> {
    let outcome = store
        .select_region(&source_id, normalized_x, normalized_y, &settings)
        .map_err(CommandErrorDto::from)?
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;
    eprintln!(
        "[image] edit region changed_pixels={} can_undo={} can_redo={}",
        outcome.changed_pixels, outcome.can_undo, outcome.can_redo
    );
    Ok(outcome.into())
}

/// Aplica un trazo manual (goma o restauración) sobre la máscara editable.
///
/// Los puntos llegan agrupados por trazo en coordenadas normalizadas; Rust
/// rasteriza el pincel a resolución completa y registra solo los píxeles que
/// cambiaron en el historial.
#[tauri::command]
pub async fn apply_edit_stroke(
    source_id: String,
    tool: StrokeTool,
    brush_size: u32,
    points: Vec<NormalizedPointDto>,
    store: State<'_, ImageStore>,
) -> Result<EditResultDto, CommandErrorDto> {
    let points: Vec<(f32, f32)> = points.into_iter().map(|point| (point.x, point.y)).collect();
    let outcome = store
        .apply_stroke(&source_id, tool, brush_size, &points)
        .map_err(CommandErrorDto::from)?
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;
    eprintln!(
        "[image] edit stroke changed_pixels={} can_undo={} can_redo={}",
        outcome.changed_pixels, outcome.can_undo, outcome.can_redo
    );
    Ok(outcome.into())
}

/// Elimina uno o varios colores exactos de la paleta cuantizada únicamente
/// dentro del polígono del lazo. La selección completa se registra como un
/// único paso atómico del historial y se reaplica al regenerar el resultado.
#[tauri::command]
pub async fn delete_colors_in_selection(
    source_id: String,
    polygon: Vec<NormalizedPointDto>,
    colors: Vec<RgbaColorDto>,
    settings: ImageProcessingSettings,
    store: State<'_, ImageStore>,
) -> Result<EditResultDto, CommandErrorDto> {
    let points: Vec<(f32, f32)> = polygon
        .into_iter()
        .map(|point| (point.x, point.y))
        .collect();
    let rgba_colors: Vec<[u8; 4]> = colors
        .into_iter()
        .map(|color| [color.r, color.g, color.b, color.a])
        .collect();
    let outcome = store
        .delete_colors_in_selection(&source_id, &points, &rgba_colors, &settings)
        .map_err(CommandErrorDto::from)?
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;
    eprintln!(
        "[image] edit color deletion changed_pixels={} colors={} can_undo={} can_redo={}",
        outcome.changed_pixels,
        rgba_colors.len(),
        outcome.can_undo,
        outcome.can_redo
    );
    Ok(outcome.into())
}

/// Une dos colores dentro del polígono del lazo: convierte los píxeles del
/// color de origen en el RGBA exacto del destino, como una única operación
/// semántica del historial compartido.
#[tauri::command]
pub async fn merge_colors_in_selection(
    source_id: String,
    polygon: Vec<NormalizedPointDto>,
    source: RgbaColorDto,
    target: RgbaColorDto,
    settings: ImageProcessingSettings,
    store: State<'_, ImageStore>,
) -> Result<EditResultDto, CommandErrorDto> {
    let points: Vec<(f32, f32)> = polygon
        .into_iter()
        .map(|point| (point.x, point.y))
        .collect();
    let outcome = store
        .merge_colors_in_selection(
            &source_id,
            &points,
            [source.r, source.g, source.b, source.a],
            [target.r, target.g, target.b, target.a],
            &settings,
        )
        .map_err(CommandErrorDto::from)?
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;
    eprintln!(
        "[image] edit color merge changed_pixels={} can_undo={} can_redo={}",
        outcome.changed_pixels, outcome.can_undo, outcome.can_redo
    );
    Ok(outcome.into())
}

/// Deshace la última edición manual de la máscara.
#[tauri::command]
pub async fn undo_edit(
    source_id: String,
    store: State<'_, ImageStore>,
) -> Result<EditResultDto, CommandErrorDto> {
    let outcome = store
        .undo(&source_id)
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;
    Ok(outcome.into())
}

/// Rehace la siguiente edición manual descartada por un deshacer.
#[tauri::command]
pub async fn redo_edit(
    source_id: String,
    store: State<'_, ImageStore>,
) -> Result<EditResultDto, CommandErrorDto> {
    let outcome = store
        .redo(&source_id)
        .ok_or_else(|| CommandErrorDto::from(ImageProcessingError::SourceNotFound))?;
    Ok(outcome.into())
}

/// Libera la memoria asociada a una imagen importada.
#[tauri::command]
pub async fn release_image(
    source_id: String,
    store: State<'_, ImageStore>,
) -> Result<(), CommandErrorDto> {
    store.remove(&source_id);
    Ok(())
}

fn build_result_preview(
    image: &image::RgbaImage,
    quantized: bool,
) -> Result<crate::image_processing::preview::PreviewImage, ImageProcessingError> {
    let resampling = if quantized {
        PreviewResampling::Nearest
    } else {
        PreviewResampling::Smooth
    };
    build_preview_with(image, PREVIEW_MAX_DIMENSION, resampling)
}

fn log_and_convert(error: ImageProcessingError) -> CommandErrorDto {
    eprintln!("[image] import failed code={}", error.code());
    CommandErrorDto::from(error)
}
