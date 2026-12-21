use image::RgbaImage;
use serde::{Deserialize, Serialize};

use crate::image_processing::adjustments::apply_tonal_adjustments;
use crate::image_processing::background::remove_background_connected_to_borders;
use crate::image_processing::edges::sharpen_edges;
use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::noise::{NoiseLevel, reduce_noise};
use crate::image_processing::quantize::quantize_image;

/// Ajustes tipados que describen todas las operaciones de preparación.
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
    /// Paleta completa si la reducción de color estaba activa; vacía si no.
    pub palette: Vec<[u8; 4]>,
    /// Colores visibles (entradas de paleta con alfa mayor que cero).
    pub visible_color_count: u32,
    /// Verdadero si algún píxel del resultado tiene alfa menor que 255.
    pub has_transparency: bool,
}

/// Ejecuta el pipeline determinista sobre una copia de la imagen original.
///
/// Orden (fijado por `DATA.md`):
/// 1. Copia RGBA de la original (el original nunca se modifica).
/// 2. Eliminación de fondo por flood fill desde bordes, si está activa y hay muestra.
/// 3. Brillo, contraste y saturación.
/// 4. Reducción de ruido.
/// 5. Definición de bordes.
/// 6. Cuantización de colores al final, si está activa.
///
/// La generación de la vista previa reducida es responsabilidad de
/// `preview::build_preview` y se ejecuta después de este pipeline.
pub fn process_image(
    original: &RgbaImage,
    settings: &ImageProcessingSettings,
) -> Result<ProcessedImage, ImageProcessingError> {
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

    apply_tonal_adjustments(
        &mut working,
        settings.adjustments.brightness,
        settings.adjustments.contrast,
        settings.adjustments.saturation,
    );

    reduce_noise(&mut working, settings.noise_reduction);

    sharpen_edges(&mut working, settings.adjustments.sharpness);

    let (palette, visible_color_count) = if settings.color_reduction.enabled {
        let quantized = quantize_image(
            &working,
            settings.color_reduction.max_colors,
            settings.color_reduction.dithering,
        )?;
        working = quantized.pixels;
        (quantized.palette, quantized.visible_color_count)
    } else {
        (Vec::new(), 0)
    };

    let has_transparency = working.pixels().any(|pixel| pixel[3] < 255);

    Ok(ProcessedImage {
        image: working,
        palette,
        visible_color_count,
        has_transparency,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn fixture() -> RgbaImage {
        let mut image = RgbaImage::new(7, 7);
        for pixel in image.pixels_mut() {
            *pixel = Rgba([250, 250, 250, 255]);
        }
        for y in 2..5 {
            for x in 2..5 {
                image.put_pixel(x, y, Rgba([30, 90, 200, 255]));
            }
        }
        image.put_pixel(6, 0, Rgba([0, 0, 0, 0]));
        image
    }

    #[test]
    fn neutral_settings_are_identity_and_never_mutate_original() {
        let original = fixture();
        let snapshot = original.clone();
        let settings = ImageProcessingSettings::default();
        let processed = process_image(&original, &settings).expect("pipeline válido");

        assert_eq!(processed.image, original);
        assert_eq!(original, snapshot);
        assert!(processed.palette.is_empty());
        assert_eq!(processed.visible_color_count, 0);
        assert!(processed.has_transparency);
    }

    #[test]
    fn reset_to_defaults_regenerates_the_original_result() {
        let original = fixture();
        let mut custom = ImageProcessingSettings::default();
        custom.adjustments.brightness = 40;
        custom.noise_reduction = NoiseLevel::Medium;
        let changed = process_image(&original, &custom).expect("pipeline con ajustes");
        assert_ne!(changed.image, original);

        let reset =
            process_image(&original, &ImageProcessingSettings::default()).expect("pipeline neutro");
        assert_eq!(reset.image, original);
    }

    #[test]
    fn background_removal_affects_only_connected_region() {
        let original = fixture();
        let mut settings = ImageProcessingSettings::default();
        settings.background.enabled = true;
        settings.background.sample_color = Some(SampleColor {
            r: 250,
            g: 250,
            b: 250,
        });
        settings.background.tolerance = 2;

        let processed = process_image(&original, &settings).expect("pipeline válido");
        assert_eq!(processed.image.get_pixel(0, 0)[3], 0);
        assert_eq!(processed.image.get_pixel(3, 3)[3], 255);
        assert_eq!(processed.image.get_pixel(3, 3)[2], 200);
    }

    #[test]
    fn tonal_adjustments_change_pixels_predictably() {
        let original = fixture();
        let mut settings = ImageProcessingSettings::default();
        settings.adjustments.brightness = 100;
        let processed = process_image(&original, &settings).expect("pipeline válido");
        let pixel = processed.image.get_pixel(3, 3);
        assert_eq!([pixel[0], pixel[1], pixel[2]], [255, 255, 255]);
    }

    #[test]
    fn noise_and_sharpness_are_real_steps_in_the_pipeline() {
        let mut original = RgbaImage::from_pixel(7, 7, Rgba([240, 240, 240, 255]));
        original.put_pixel(3, 3, Rgba([0, 0, 0, 255]));

        let noise_settings = ImageProcessingSettings {
            noise_reduction: NoiseLevel::Low,
            ..ImageProcessingSettings::default()
        };
        let denoised = process_image(&original, &noise_settings).expect("pipeline válido");
        assert_eq!(denoised.image.get_pixel(3, 3)[0], 240);

        let mut sharp_settings = ImageProcessingSettings::default();
        sharp_settings.adjustments.sharpness = 60;
        let mut edge = RgbaImage::new(5, 3);
        for y in 0..3 {
            for x in 0..5 {
                let value = if x < 2 { 80 } else { 180 };
                edge.put_pixel(x, y, Rgba([value, value, value, 255]));
            }
        }
        let sharpened = process_image(&edge, &sharp_settings).expect("pipeline válido");
        assert!(sharpened.image.get_pixel(2, 1)[0] > 180);
    }

    #[test]
    fn quantization_reduces_colors_and_preserves_alpha() {
        let mut original = RgbaImage::new(16, 16);
        let colors = [
            [255, 0, 0, 255],
            [0, 180, 0, 255],
            [0, 0, 255, 255],
            [255, 255, 0, 255],
        ];
        for y in 0..16 {
            for x in 0..16 {
                if y >= 12 {
                    original.put_pixel(x, y, Rgba([0, 0, 0, 0]));
                } else {
                    let color_index = (((x / 4) + (y / 4) * 4) as usize) % colors.len();
                    original.put_pixel(x, y, Rgba(colors[color_index]));
                }
            }
        }

        let mut settings = ImageProcessingSettings::default();
        settings.color_reduction.enabled = true;
        settings.color_reduction.max_colors = 3;
        let processed = process_image(&original, &settings).expect("pipeline válido");

        assert!(!processed.palette.is_empty());
        assert!(processed.palette.len() <= 3);
        assert!(processed.visible_color_count <= 3);
        assert_eq!(processed.image.get_pixel(0, 15)[3], 0);
        assert_eq!(processed.image.get_pixel(0, 0)[3], 255);
    }

    #[test]
    fn pipeline_is_deterministic_and_rejects_invalid_ranges() {
        let original = fixture();
        let mut settings = ImageProcessingSettings::default();
        settings.adjustments.brightness = 15;
        settings.adjustments.contrast = 20;
        settings.noise_reduction = NoiseLevel::High;
        settings.color_reduction.enabled = true;
        settings.color_reduction.max_colors = 5;

        let first = process_image(&original, &settings).expect("pipeline válido");
        let second = process_image(&original, &settings).expect("pipeline válido");
        assert_eq!(first.image, second.image);
        assert_eq!(first.palette, second.palette);

        let mut invalid_tolerance = ImageProcessingSettings::default();
        invalid_tolerance.background.tolerance = 120;
        assert!(process_image(&original, &invalid_tolerance).is_err());

        let mut invalid_colors = ImageProcessingSettings::default();
        invalid_colors.color_reduction.max_colors = 1;
        assert!(process_image(&original, &invalid_colors).is_err());

        let mut invalid_sharpness = ImageProcessingSettings::default();
        invalid_sharpness.adjustments.sharpness = 101;
        assert!(process_image(&original, &invalid_sharpness).is_err());
    }
}
