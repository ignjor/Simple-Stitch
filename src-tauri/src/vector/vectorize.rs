//! Punto de entrada del motor de vectorización: resultado procesado en
//! memoria → mapa de etiquetas exacto → VTracer (Cutout + Spline) →
//! documento vectorial propio validado.

use std::sync::Arc;

use image::RgbaImage;

use crate::vector::build::{DocumentBuildInput, build_vector_document};
use crate::vector::error::VectorError;
use crate::vector::exact_frontend::{VectorizationOptions, build_pipeline, color_image_from_rgba};
use crate::vector::label_map::{AlphaReport, LabelMap, build_label_map};
use crate::vector::model::{RasterToDesignTransform, VectorDocument};

/// Entrada completa del motor de vectorización.
pub struct VectorizeInput<'a> {
    pub source_id: &'a str,
    pub raster_revision: u64,
    pub image: &'a RgbaImage,
    pub palette: &'a [[u8; 4]],
    pub transform: RasterToDesignTransform,
    pub options: VectorizationOptions,
}

/// Resultado del motor: documento validado y mapa de etiquetas de origen que
/// se conserva para la comparación raster tras las ediciones.
#[derive(Debug)]
pub struct VectorizedOutput {
    pub document: VectorDocument,
    pub label_map: Arc<LabelMap>,
}

/// Resumen de transparencia del resultado procesado, para avisar antes de
/// vectorizar sin construir el mapa completo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RasterAlphaSummary {
    pub width: u32,
    pub height: u32,
    pub partial_alpha_pixels: u32,
    pub transparent_pixels: u32,
}

pub fn summarize_raster_alpha(image: &RgbaImage) -> RasterAlphaSummary {
    let mut partial_alpha_pixels = 0u32;
    let mut transparent_pixels = 0u32;
    for pixel in image.pixels() {
        if pixel[3] == 0 {
            transparent_pixels += 1;
        } else if pixel[3] < 255 {
            partial_alpha_pixels += 1;
        }
    }
    RasterAlphaSummary {
        width: image.width(),
        height: image.height(),
        partial_alpha_pixels,
        transparent_pixels,
    }
}

/// Ejecuta la vectorización completa dentro de Rust.
pub fn vectorize(input: &VectorizeInput) -> Result<VectorizedOutput, VectorError> {
    input.options.validate()?;
    if !input.transform.is_valid() {
        return Err(VectorError::InvalidParameters(
            "la transformación del diseño no es válida".to_string(),
        ));
    }
    if input.image.width() != input.transform.raster_width_px
        || input.image.height() != input.transform.raster_height_px
    {
        return Err(VectorError::InvalidParameters(
            "las dimensiones del diseño no coinciden con la imagen procesada".to_string(),
        ));
    }

    let (map, alpha_report): (LabelMap, AlphaReport) =
        build_label_map(input.image, input.palette, input.options.alpha_threshold)?;
    let map = Arc::new(map);

    let pipeline = build_pipeline(&input.options, Arc::clone(&map))?;
    let color_image = color_image_from_rgba(input.image);
    let vector_doc = pipeline
        .run(&color_image)
        .map_err(|error| VectorError::Tracing(error.to_string()))?;

    let document = build_vector_document(
        &vector_doc,
        &DocumentBuildInput {
            source_id: input.source_id,
            raster_revision: input.raster_revision,
            transform: input.transform.clone(),
            options: &input.options,
            alpha_report,
            map: &map,
        },
    )?;

    Ok(VectorizedOutput {
        document,
        label_map: map,
    })
}

#[cfg(test)]
#[path = "vectorize_tests.rs"]
mod tests;
