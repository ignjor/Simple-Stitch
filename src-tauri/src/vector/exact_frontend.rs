//! Integración con VTracer 1.0 mediante su interfaz pública `Frontend`.
//!
//! El frontend categórico propio alimenta el pipeline de mosaico (Cutout) con
//! el mapa de etiquetas exacto: cada capa corresponde a un color real de la
//! paleta y su máscara contiene únicamente sus píxeles. Así VTracer no vuelve
//! a agrupar colores, no cuantiza y no interpreta la transparencia como un
//! color de hilo. El trazado, la detección de esquinas, las curvas Bézier y
//! los límites compartidos los genera VTracer.

use std::sync::Arc;

use serde::Deserialize;
use visioncortex::BinaryImage;
use vtracer::colorfit::Identity;
use vtracer::frontend::Frontend;
use vtracer::ir::{Layer, Paint, RegionMask, Segmentation};
use vtracer::{Clustering, Color, ColorImage, Config, FitMode, Hierarchical, Pipeline, PointI32};

use crate::vector::error::VectorError;
use crate::vector::label_map::{LabelMap, OUTSIDE};

/// Identidad de la configuración del motor guardada en cada documento.
pub const VECTOR_BASE_VERSION: &str = "vtracer-1.0.0+cutout/exact-labels-v1";

/// Modo de ajuste de curvas expuesto en los parámetros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FitModeChoice {
    Pixel,
    Polygon,
    Spline,
}

impl FitModeChoice {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pixel => "pixel",
            Self::Polygon => "polygon",
            Self::Spline => "spline",
        }
    }

    fn to_vtracer(self) -> FitMode {
        match self {
            Self::Pixel => FitMode::Pixel,
            Self::Polygon => FitMode::Polygon,
            Self::Spline => FitMode::Spline,
        }
    }
}

/// Opciones de vectorización con valores iniciales orientativos.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorizationOptions {
    /// Umbral de alfa (1..=255) para incluir píxeles semitransparentes.
    pub alpha_threshold: u8,
    pub fit_mode: FitModeChoice,
    /// Tolerancia de simplificación de curvas en píxeles (`0` = desactivada).
    pub simplify_px: f64,
    pub corner_threshold_deg: i32,
    pub length_threshold_px: f64,
    pub splice_threshold_deg: i32,
    pub max_iterations: usize,
}

impl Default for VectorizationOptions {
    fn default() -> Self {
        Self {
            alpha_threshold: 128,
            fit_mode: FitModeChoice::Spline,
            simplify_px: 0.4,
            corner_threshold_deg: 75,
            length_threshold_px: 2.5,
            splice_threshold_deg: 65,
            max_iterations: 10,
        }
    }
}

impl VectorizationOptions {
    pub fn validate(&self) -> Result<(), VectorError> {
        if self.alpha_threshold == 0 {
            return Err(VectorError::InvalidParameters(
                "el umbral de alfa debe estar entre 1 y 255".to_string(),
            ));
        }
        if !(0..=180).contains(&self.corner_threshold_deg) {
            return Err(VectorError::InvalidParameters(
                "el umbral de esquina debe estar entre 0 y 180 grados".to_string(),
            ));
        }
        if !(0..=180).contains(&self.splice_threshold_deg) {
            return Err(VectorError::InvalidParameters(
                "el umbral de empalme debe estar entre 0 y 180 grados".to_string(),
            ));
        }
        if !(1.0..=20.0).contains(&self.length_threshold_px) {
            return Err(VectorError::InvalidParameters(
                "la longitud mínima de segmento debe estar entre 1 y 20 píxeles".to_string(),
            ));
        }
        if !(0.0..=10.0).contains(&self.simplify_px) {
            return Err(VectorError::InvalidParameters(
                "la tolerancia de simplificación debe estar entre 0 y 10 píxeles".to_string(),
            ));
        }
        if !(1..=30).contains(&self.max_iterations) {
            return Err(VectorError::InvalidParameters(
                "las iteraciones máximas deben estar entre 1 y 30".to_string(),
            ));
        }
        Ok(())
    }
}

/// Frontend que entrega a VTracer el mapa de etiquetas exacto del resultado
/// procesado, sin clustering ni cuantización adicionales.
pub struct ExactLabelFrontend {
    map: Arc<LabelMap>,
}

impl ExactLabelFrontend {
    pub fn new(map: Arc<LabelMap>) -> Self {
        Self { map }
    }
}

impl Frontend for ExactLabelFrontend {
    fn segment(&self, img: &ColorImage) -> Result<Segmentation, vtracer::Error> {
        if img.width != self.map.width as usize || img.height != self.map.height as usize {
            return Err(vtracer::Error::Other(
                "las dimensiones de la imagen no coinciden con el mapa de etiquetas".to_string(),
            ));
        }
        let width = self.map.width as usize;
        let height = self.map.height as usize;
        let label_count = self.map.rgb.len();

        // Rectángulo envolvente por etiqueta en un único recorrido.
        let mut bounds: Vec<Option<(usize, usize, usize, usize)>> = vec![None; label_count];
        for y in 0..height {
            for x in 0..width {
                let label = self.map.labels[y * width + x];
                if label == OUTSIDE {
                    continue;
                }
                let entry = &mut bounds[label as usize];
                *entry = Some(match *entry {
                    None => (x, y, x, y),
                    Some((min_x, min_y, max_x, max_y)) => {
                        (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y))
                    }
                });
            }
        }

        let mut segment = Segmentation::new(self.map.width, self.map.height);
        for (label_index, rgb) in self.map.rgb.iter().enumerate() {
            let Some((min_x, min_y, max_x, max_y)) = bounds[label_index] else {
                continue;
            };
            let mask_width = max_x - min_x + 1;
            let mask_height = max_y - min_y + 1;
            let mut image = BinaryImage::new_w_h(mask_width, mask_height);
            for local_y in 0..mask_height {
                for local_x in 0..mask_width {
                    let global_x = min_x + local_x;
                    let global_y = min_y + local_y;
                    if self.map.labels[global_y * width + global_x] == label_index as u32 {
                        image.set_pixel(local_x, local_y, true);
                    }
                }
            }
            segment.layers.push(Layer {
                paint: Paint::Solid(Color::new(rgb[0], rgb[1], rgb[2])),
                mask: RegionMask::new(
                    image,
                    PointI32 {
                        x: min_x as i32,
                        y: min_y as i32,
                    },
                ),
            });
        }
        Ok(segment)
    }
}

/// Construye el pipeline de VTracer: mosaico sin costuras (`Cutout`) con
/// ajuste `Spline` (o el modo solicitado), sin filtro de moteado, sin
/// cuantización, con colores exactos del frontend categórico.
pub fn build_pipeline(
    options: &VectorizationOptions,
    map: Arc<LabelMap>,
) -> Result<Pipeline, VectorError> {
    let config = Config {
        clustering: Clustering::ColorCluster,
        hierarchical: Hierarchical::Cutout,
        mode: options.fit_mode.to_vtracer(),
        color_precision: 8,
        layer_difference: 0,
        filter_speckle: 0,
        max_colors: None,
        palette: Vec::new(),
        corner_threshold: options.corner_threshold_deg,
        length_threshold: options.length_threshold_px,
        splice_threshold: options.splice_threshold_deg,
        max_iterations: options.max_iterations,
        simplify: (options.simplify_px > 0.0).then_some(options.simplify_px),
        path_precision: None,
        optimize: 0,
        ..Config::default()
    };

    let mut pipeline = config
        .build()
        .map_err(|error| VectorError::Tracing(error.to_string()))?;
    pipeline.frontend = Box::new(ExactLabelFrontend::new(map));
    pipeline.color_fitters = vec![Box::new(Identity)];
    pipeline.optimizers = Vec::new();
    Ok(pipeline)
}

/// Convierte la imagen RGBA procesada al formato de entrada de VTracer.
pub fn color_image_from_rgba(image: &image::RgbaImage) -> ColorImage {
    ColorImage {
        pixels: image.as_raw().clone(),
        width: image.width() as usize,
        height: image.height() as usize,
    }
}
