use image::RgbaImage;
use serde::{Deserialize, Serialize};

use crate::image_processing::adjustments::apply_tonal_adjustments;
use crate::image_processing::background::remove_background_connected_to_borders;
use crate::image_processing::color_removal::{ColorOperation, apply_color_operations};
use crate::image_processing::edges::sharpen_edges;
use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::mask::CorrectionMask;
use crate::image_processing::noise::{NoiseLevel, reduce_noise};
use crate::image_processing::quantize::{PaletteEntry, collect_palette_stats, quantize_image};

/// Ajustes tipados que describen todas las operaciones de procesamiento.
///
/// Es el contrato serializable que viaja entre React y Rust (`camelCase` en
/// JSON). Cualquier cambio aquí debe reflejarse en `src/types/image.ts` y
/// validarse antes de procesar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ImageProcessingSettings {
    pub background: BackgroundSettings,
    pub color_reduction: ColorReductionSettings,
    pub adjustments: AdjustmentSettings,
    pub noise_reduction: NoiseLevel,
}

impl Default for ImageProcessingSettings {
    fn default() -> Self {
        Self {
            background: BackgroundSettings::default(),
            color_reduction: ColorReductionSettings::default(),
            adjustments: AdjustmentSettings::default(),
            noise_reduction: NoiseLevel::Off,
        }
    }
}

/// Configuración de eliminación de fondo por flood fill desde los bordes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BackgroundSettings {
    pub enabled: bool,
    pub sample_color: Option<SampleColor>,
    /// Tolerancia 0..=100 sobre la distancia perceptual ponderada.
    pub tolerance: u8,
}

impl Default for BackgroundSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            sample_color: None,
            tolerance: 12,
        }
    }
}

/// Color RGB de muestra para la eliminación de fondo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Configuración de reducción de paleta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ColorReductionSettings {
    pub enabled: bool,
    /// Máximo de colores de la paleta (2..=256 en el motor).
    pub max_colors: u32,
    pub dithering: bool,
}

impl Default for ColorReductionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            max_colors: 16,
            dithering: false,
        }
    }
}

/// Ajustes tonales y definición de bordes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AdjustmentSettings {
    /// Brillo -100..=100.
    pub brightness: i32,
    /// Contraste -100..=100.
    pub contrast: i32,
    /// Saturación -100..=100.
    pub saturation: i32,
    /// Definición de bordes 0..=100.
    pub sharpness: u8,
}

impl ImageProcessingSettings {
    /// Valida rangos antes de ejecutar el pipeline o reservar memoria.
    pub fn validate(&self) -> Result<(), ImageProcessingError> {
        if self.background.tolerance > 100 {
            return Err(ImageProcessingError::InvalidSettings(
                "la tolerancia debe estar entre 0 y 100".to_string(),
            ));
        }
        if !(2..=256).contains(&self.color_reduction.max_colors) {
            return Err(ImageProcessingError::InvalidSettings(
                "la cantidad de colores debe estar entre 2 y 256".to_string(),
            ));
        }
        let tonal = [
            ("el brillo", self.adjustments.brightness),
            ("el contraste", self.adjustments.contrast),
            ("la saturación", self.adjustments.saturation),
        ];
        for (name, value) in tonal {
            if !(-100..=100).contains(&value) {
                return Err(ImageProcessingError::InvalidSettings(format!(
                    "{name} debe estar entre -100 y 100"
                )));
            }
        }
        if self.adjustments.sharpness > 100 {
            return Err(ImageProcessingError::InvalidSettings(
                "la definición de bordes debe estar entre 0 y 100".to_string(),
            ));
        }
        Ok(())
    }
}

/// Resultado del pipeline sobre una copia derivada de la imagen original.
pub struct ProcessedImage {
    pub image: RgbaImage,
    /// Paleta visible final (color exacto y recuento de píxeles) si la
    /// reducción de color estaba activa; vacía si no.
    pub palette: Vec<PaletteEntry>,
    /// Número de colores visibles distintos presentes en el resultado final.
    pub visible_color_count: u32,
    /// Verdadero si algún píxel del resultado tiene alfa menor que 255.
    pub has_transparency: bool,
}

/// Resultado cuantizado base antes de aplicar las operaciones locales de color.
///
/// Se mantiene separado de las correcciones locales para poder reutilizarlo y
/// reaplicar las operaciones semánticas cuando cambian o se deshacen.
pub struct QuantizedBase {
    pub image: RgbaImage,
    /// Paleta visible de la cuantización base, en orden estable.
    pub palette: Vec<[u8; 4]>,
}

/// Construye la imagen base antes de los ajustes tonales y de detalle.
///
/// Orden:
/// 1. Copia RGBA de la original (el original nunca se modifica).
/// 2. Eliminación de fondo exterior por flood fill desde bordes, si está activa.
/// 3. Máscara de correcciones: regiones seleccionadas y goma a transparente;
///    restauración con los píxeles exactos de la original.
///
/// Esta imagen base también sirve para calcular qué región está visible al
/// seleccionarla con el ratón.
pub fn prepare_base_image(
    original: &RgbaImage,
    settings: &ImageProcessingSettings,
    mask: Option<&CorrectionMask>,
) -> Result<RgbaImage, ImageProcessingError> {
    settings.validate()?;

    let mut working = original.clone();

    if settings.background.enabled
        && let Some(sample) = settings.background.sample_color
    {
        remove_background_connected_to_borders(
            &mut working,
            [sample.r, sample.g, sample.b],
            settings.background.tolerance,
        );
    }

    if let Some(mask) = mask {
        mask.apply_to_image(original, &mut working)?;
    }

    Ok(working)
}

/// Construye el resultado cuantizado base, antes de las eliminaciones locales
/// de color.
///
/// Orden:
/// 1. Imagen base: copia de la original, fondo exterior y máscara.
/// 2. Brillo, contraste y saturación.
/// 3. Reducción de ruido.
/// 4. Definición de bordes.
/// 5. Cuantización de colores al final, si está activa.
pub fn build_quantized_base(
    original: &RgbaImage,
    settings: &ImageProcessingSettings,
    mask: Option<&CorrectionMask>,
) -> Result<QuantizedBase, ImageProcessingError> {
    let mut working = prepare_base_image(original, settings, mask)?;

    apply_tonal_adjustments(
        &mut working,
        settings.adjustments.brightness,
        settings.adjustments.contrast,
        settings.adjustments.saturation,
    );

    reduce_noise(&mut working, settings.noise_reduction);

    sharpen_edges(&mut working, settings.adjustments.sharpness);

    let palette = if settings.color_reduction.enabled {
        let quantized = quantize_image(
            &working,
            settings.color_reduction.max_colors,
            settings.color_reduction.dithering,
        )?;
        working = quantized.pixels;
        quantized.palette
    } else {
        Vec::new()
    };

    Ok(QuantizedBase {
        image: working,
        palette,
    })
}

/// Aplica las operaciones locales de color sobre el resultado cuantizado y
/// calcula la paleta visible final con recuentos de píxeles.
///
/// Si la reducción de color está desactivada no existe paleta cuantizada:
/// las operaciones se conservan en el historial pero no se aplican hasta que
/// vuelva a haber una cuantización con colores exactos coincidentes. Las
/// uniones exigen además que origen y destino existan exactamente en la paleta
/// base; si falta alguno, la operación no se aplica ni se pierde su registro.
pub fn process_from_base(
    base: &QuantizedBase,
    settings: &ImageProcessingSettings,
    color_operations: &[ColorOperation],
) -> Result<ProcessedImage, ImageProcessingError> {
    let mut working = base.image.clone();

    if settings.color_reduction.enabled && !color_operations.is_empty() {
        apply_color_operations(&mut working, &base.palette, color_operations)?;
    }

    let palette = if settings.color_reduction.enabled {
        collect_palette_stats(&working, &base.palette)
    } else {
        Vec::new()
    };
    let visible_color_count = palette.len() as u32;
    let has_transparency = working.pixels().any(|pixel| pixel[3] < 255);

    Ok(ProcessedImage {
        image: working,
        palette,
        visible_color_count,
        has_transparency,
    })
}

/// Ejecuta el pipeline determinista sobre una copia de la imagen original.
///
/// Orden (fijado por `DATA.md`):
/// 1. Imagen base: copia de la original, fondo exterior y máscara.
/// 2. Brillo, contraste y saturación.
/// 3. Reducción de ruido.
/// 4. Definición de bordes.
/// 5. Cuantización de colores al final, si está activa.
/// 6. Operaciones locales de color por polígono (eliminación y unión) sobre el
///    resultado cuantizado.
/// 7. Recuento de colores visibles y paleta final.
///
/// La máscara se aplica después del fondo automático y antes de los ajustes,
/// de modo que cambiar color, tono o detalle nunca pierde las correcciones.
/// La generación de la vista previa reducida es responsabilidad de `preview` y
/// se ejecuta después de este pipeline.
#[cfg(test)]
pub fn process_image_with_mask(
    original: &RgbaImage,
    settings: &ImageProcessingSettings,
    mask: Option<&CorrectionMask>,
) -> Result<ProcessedImage, ImageProcessingError> {
    let base = build_quantized_base(original, settings, mask)?;
    process_from_base(&base, settings, &[])
}

/// Ejecuta el pipeline completo incluyendo operaciones locales de color.
#[cfg(test)]
pub fn process_image_with_edits(
    original: &RgbaImage,
    settings: &ImageProcessingSettings,
    mask: Option<&CorrectionMask>,
    color_operations: &[ColorOperation],
) -> Result<ProcessedImage, ImageProcessingError> {
    let base = build_quantized_base(original, settings, mask)?;
    process_from_base(&base, settings, color_operations)
}

#[cfg(test)]
#[path = "pipeline_tests.rs"]
mod tests;
