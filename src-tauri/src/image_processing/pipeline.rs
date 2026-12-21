use image::RgbaImage;
use serde::{Deserialize, Serialize};

use crate::image_processing::adjustments::apply_tonal_adjustments;
use crate::image_processing::background::remove_background_connected_to_borders;
use crate::image_processing::color_removal::{ColorDeletionOperation, apply_color_deletions};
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

/// Resultado cuantizado base antes de aplicar eliminaciones locales de color.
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

/// Aplica las eliminaciones locales de color sobre el resultado cuantizado y
/// calcula la paleta visible final con recuentos de píxeles.
///
/// Si la reducción de color está desactivada no existe paleta cuantizada:
/// las operaciones se conservan en el historial pero no se aplican hasta que
/// vuelva a haber una cuantización con colores exactos coincidentes.
pub fn process_from_base(
    base: &QuantizedBase,
    settings: &ImageProcessingSettings,
    color_deletions: &[ColorDeletionOperation],
) -> Result<ProcessedImage, ImageProcessingError> {
    let mut working = base.image.clone();

    if settings.color_reduction.enabled && !color_deletions.is_empty() {
        apply_color_deletions(&mut working, color_deletions)?;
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
/// 6. Eliminaciones locales de color por polígono sobre el resultado cuantizado.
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

/// Ejecuta el pipeline completo incluyendo eliminaciones locales de color.
#[cfg(test)]
pub fn process_image_with_edits(
    original: &RgbaImage,
    settings: &ImageProcessingSettings,
    mask: Option<&CorrectionMask>,
    color_deletions: &[ColorDeletionOperation],
) -> Result<ProcessedImage, ImageProcessingError> {
    let base = build_quantized_base(original, settings, mask)?;
    process_from_base(&base, settings, color_deletions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image_processing::edits::{
        EditHistory, StrokeTool, apply_state_to_indices, apply_stroke,
    };
    use crate::image_processing::mask::{EDIT_ERASE, EDIT_RESTORE, select_region_indices};
    use image::{Rgba, RgbaImage};

    fn process_image(
        original: &RgbaImage,
        settings: &ImageProcessingSettings,
    ) -> Result<ProcessedImage, ImageProcessingError> {
        process_image_with_mask(original, settings, None)
    }

    const LETTER_O: [&str; 9] = [
        " ##### ", "#     #", "#     #", "#     #", "#     #", "#     #", "#     #", "#     #",
        " ##### ",
    ];
    const LETTER_A: [&str; 9] = [
        "  ###  ", " #   # ", "#     #", "#     #", "#######", "#     #", "#     #", "#     #",
        "#     #",
    ];
    const LETTER_B: [&str; 9] = [
        "###### ", "#     #", "#     #", "#     #", "###### ", "#     #", "#     #", "#     #",
        "###### ",
    ];
    const LETTER_R: [&str; 9] = [
        "###### ", "#     #", "#     #", "#     #", "###### ", "#   #  ", "#    # ", "#     #",
        "#     #",
    ];

    fn letter_image(rows: &[&str], foreground: [u8; 4], background: [u8; 4]) -> RgbaImage {
        let width = rows[0].len() as u32;
        let height = rows.len() as u32;
        let mut image = RgbaImage::from_pixel(width, height, Rgba(background));
        for (y, row) in rows.iter().enumerate() {
            for (x, glyph) in row.chars().enumerate() {
                if glyph == '#' {
                    image.put_pixel(x as u32, y as u32, Rgba(foreground));
                }
            }
        }
        image
    }

    fn normalized_center(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
        (
            (x as f32 + 0.5) / width as f32,
            (y as f32 + 0.5) / height as f32,
        )
    }

    fn exterior_settings(sample: [u8; 3], tolerance: u8) -> ImageProcessingSettings {
        let mut settings = ImageProcessingSettings::default();
        settings.background.enabled = true;
        settings.background.sample_color = Some(SampleColor {
            r: sample[0],
            g: sample[1],
            b: sample[2],
        });
        settings.background.tolerance = tolerance;
        settings
    }

    #[test]
    fn letter_o_removes_exterior_then_selected_interior_keeping_ring() {
        let original = letter_image(&LETTER_O, [20, 20, 20, 255], [255, 255, 255, 255]);
        let snapshot = original.clone();
        let settings = exterior_settings([255, 255, 255], 0);
        let mut mask = CorrectionMask::new(7, 9);

        let exterior =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(exterior.image.get_pixel(0, 0)[3], 0);
        assert_eq!(exterior.image.get_pixel(3, 4)[3], 255);

        let (x, y) = normalized_center(3, 4, 7, 9);
        let indices = select_region_indices(&original, x, y, 0).expect("región válida");
        let changes = apply_state_to_indices(&mut mask, &indices, EDIT_ERASE);
        let processed =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");

        assert_eq!(processed.image.get_pixel(3, 4)[3], 0);
        assert_eq!(processed.image.get_pixel(0, 0)[3], 0);
        assert_eq!(processed.image.get_pixel(0, 4)[3], 255);
        assert_eq!(processed.image.get_pixel(0, 4)[0], 20);
        assert!(!changes.is_empty());
        assert_eq!(original, snapshot);
    }

    #[test]
    fn letter_a_removes_interior_without_damaging_edges() {
        let original = letter_image(&LETTER_A, [15, 15, 15, 255], [250, 250, 250, 255]);
        let settings = exterior_settings([250, 250, 250], 0);
        let mut mask = CorrectionMask::new(7, 9);
        let (x, y) = normalized_center(3, 3, 7, 9);
        let indices = select_region_indices(&original, x, y, 0).expect("región válida");
        assert!(!indices.is_empty());
        apply_state_to_indices(&mut mask, &indices, EDIT_ERASE);

        let processed =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(processed.image.get_pixel(3, 3)[3], 0);
        // Contorno, esquinas antialias y travesaño permanecen opacos.
        assert_eq!(processed.image.get_pixel(3, 4)[3], 255);
        assert_eq!(processed.image.get_pixel(0, 4)[3], 255);
        assert_eq!(processed.image.get_pixel(3, 4)[0], 15);
    }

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

    #[test]
    fn letter_b_selects_both_counters_independently_and_accumulates() {
        let original = letter_image(&LETTER_B, [25, 25, 25, 255], [255, 255, 255, 255]);
        let settings = exterior_settings([255, 255, 255], 0);
        let mut mask = CorrectionMask::new(7, 9);
        let mut history = EditHistory::new();

        let first_center = normalized_center(3, 2, 7, 9);
        let first = select_region_indices(&original, first_center.0, first_center.1, 0)
            .expect("región válida");
        history.record(apply_state_to_indices(&mut mask, &first, EDIT_ERASE));

        let after_first =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(after_first.image.get_pixel(3, 2)[3], 0);
        assert_eq!(after_first.image.get_pixel(3, 6)[3], 255);

        let second_center = normalized_center(3, 6, 7, 9);
        let second = select_region_indices(&original, second_center.0, second_center.1, 0)
            .expect("región válida");
        history.record(apply_state_to_indices(&mut mask, &second, EDIT_ERASE));

        let after_second =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(after_second.image.get_pixel(3, 2)[3], 0);
        assert_eq!(after_second.image.get_pixel(3, 6)[3], 0);
        assert_eq!(after_second.image.get_pixel(0, 4)[3], 255);

        history.undo(&mut mask);
        let after_undo =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(after_undo.image.get_pixel(3, 2)[3], 0);
        assert_eq!(after_undo.image.get_pixel(3, 6)[3], 255);

        history.redo(&mut mask);
        let after_redo =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(after_redo.image.get_pixel(3, 2)[3], 0);
        assert_eq!(after_redo.image.get_pixel(3, 6)[3], 0);
    }

    #[test]
    fn letter_r_removes_counter_and_keeps_outline() {
        let original = letter_image(&LETTER_R, [30, 30, 30, 255], [255, 255, 255, 255]);
        let settings = exterior_settings([255, 255, 255], 0);
        let mut mask = CorrectionMask::new(7, 9);
        let (x, y) = normalized_center(3, 2, 7, 9);
        let indices = select_region_indices(&original, x, y, 0).expect("región válida");
        apply_state_to_indices(&mut mask, &indices, EDIT_ERASE);

        let processed =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(processed.image.get_pixel(3, 2)[3], 0);
        assert_eq!(processed.image.get_pixel(0, 2)[3], 255);
        assert_eq!(processed.image.get_pixel(0, 6)[3], 255);
        assert_eq!(processed.image.get_pixel(3, 4)[3], 255);
    }

    #[test]
    fn flat_logos_on_white_and_colored_backgrounds_keep_their_colors() {
        let two_color = letter_image(&LETTER_O, [200, 40, 40, 255], [30, 90, 180, 255]);
        let settings = exterior_settings([30, 90, 180], 0);
        let processed = process_image(&two_color, &settings).expect("pipeline válido");
        assert_eq!(processed.image.get_pixel(0, 0)[3], 0);
        assert_eq!(processed.image.get_pixel(0, 4)[3], 255);
        assert_eq!(
            [
                processed.image.get_pixel(0, 4)[0],
                processed.image.get_pixel(0, 4)[1],
                processed.image.get_pixel(0, 4)[2]
            ],
            [200, 40, 40]
        );

        let mut three_color = RgbaImage::from_pixel(7, 7, Rgba([255, 255, 255, 255]));
        for y in 1..6 {
            for x in 1..6 {
                let on_ring = y == 1 || y == 5 || x == 1 || x == 5;
                three_color.put_pixel(
                    x,
                    y,
                    if on_ring {
                        Rgba([20, 150, 60, 255])
                    } else {
                        Rgba([240, 200, 30, 255])
                    },
                );
            }
        }
        let white_settings = exterior_settings([255, 255, 255], 0);
        let mut mask = CorrectionMask::new(7, 7);
        let (x, y) = normalized_center(3, 3, 7, 7);
        let indices = select_region_indices(&three_color, x, y, 0).expect("región válida");
        apply_state_to_indices(&mut mask, &indices, EDIT_ERASE);
        let processed = process_image_with_mask(&three_color, &white_settings, Some(&mask))
            .expect("pipeline válido");
        assert_eq!(processed.image.get_pixel(0, 0)[3], 0);
        assert_eq!(processed.image.get_pixel(1, 3)[3], 255);
        assert_eq!(
            [
                processed.image.get_pixel(1, 3)[0],
                processed.image.get_pixel(1, 3)[1],
                processed.image.get_pixel(1, 3)[2]
            ],
            [20, 150, 60]
        );
        assert_eq!(processed.image.get_pixel(3, 3)[3], 0);
    }

    #[test]
    fn erase_and_restore_strokes_recover_exact_original_pixels_and_alpha() {
        let original = RgbaImage::from_fn(8, 8, |x, y| {
            let alpha = match (x + y) % 4 {
                0 => 0,
                1 => 128,
                _ => 255,
            };
            Rgba([(x * 20) as u8, (y * 25) as u8, 90, alpha])
        });
        let snapshot = original.clone();
        let center = normalized_center(4, 4, 8, 8);
        let settings = ImageProcessingSettings::default();
        let mut mask = CorrectionMask::new(8, 8);

        let erased =
            apply_stroke(&mut mask, StrokeTool::Erase, 7, &[center]).expect("trazo válido");
        assert!(!erased.is_empty());
        let processed =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(processed.image.get_pixel(4, 4)[3], 0);
        assert_eq!(processed.image.get_pixel(3, 4)[3], 0);

        apply_stroke(&mut mask, StrokeTool::Restore, 7, &[center]).expect("trazo válido");
        let restored =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(restored.image, original);
        assert_eq!(original, snapshot);
    }

    #[test]
    fn restore_recovers_original_semitransparent_pixel_after_exterior_removal() {
        let mut original = RgbaImage::from_pixel(3, 3, Rgba([240, 240, 240, 255]));
        original.put_pixel(0, 0, Rgba([240, 240, 240, 128]));
        let snapshot = original.clone();
        let settings = exterior_settings([240, 240, 240], 0);

        let removed = process_image(&original, &settings).expect("pipeline válido");
        assert_eq!(removed.image.get_pixel(0, 0)[3], 0);

        let mut mask = CorrectionMask::new(3, 3);
        apply_state_to_indices(&mut mask, &[0], EDIT_RESTORE);
        let restored =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(*restored.image.get_pixel(0, 0), Rgba([240, 240, 240, 128]));
        assert_eq!(restored.image.get_pixel(1, 0)[3], 0);
        assert_eq!(original, snapshot);
    }

    #[test]
    fn mask_corrections_survive_tone_color_and_detail_changes() {
        let original = letter_image(&LETTER_O, [20, 20, 20, 255], [255, 255, 255, 255]);
        let snapshot = original.clone();
        let mut mask = CorrectionMask::new(7, 9);
        let interior = (4 * 7 + 3) as u32;
        apply_state_to_indices(&mut mask, &[interior], EDIT_ERASE);
        apply_state_to_indices(&mut mask, &[0], EDIT_RESTORE);

        let mut settings = exterior_settings([255, 255, 255], 0);
        settings.adjustments.brightness = 40;
        settings.adjustments.contrast = 20;
        settings.adjustments.saturation = 10;
        settings.adjustments.sharpness = 50;
        settings.noise_reduction = NoiseLevel::High;
        settings.color_reduction.enabled = true;
        settings.color_reduction.max_colors = 4;

        let processed =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(processed.image.get_pixel(3, 4)[3], 0);
        assert_eq!(processed.image.get_pixel(0, 0)[3], 255);
        assert_eq!(processed.image.get_pixel(0, 8)[3], 0);

        let neutral =
            process_image_with_mask(&original, &settings, Some(&mask)).expect("pipeline válido");
        assert_eq!(neutral.image.get_pixel(3, 4)[3], 0);
        assert_eq!(*neutral.image.get_pixel(0, 0), Rgba([255, 255, 255, 255]));
        assert_eq!(original, snapshot);
    }

    fn rect_polygon(
        min_x: f32,
        min_y: f32,
        max_x: f32,
        max_y: f32,
        width: u32,
        height: u32,
    ) -> Vec<(f32, f32)> {
        vec![
            (min_x / width as f32, min_y / height as f32),
            (max_x / width as f32, min_y / height as f32),
            (max_x / width as f32, max_y / height as f32),
            (min_x / width as f32, max_y / height as f32),
        ]
    }

    fn color_reduction_settings(max_colors: u32) -> ImageProcessingSettings {
        let mut settings = ImageProcessingSettings::default();
        settings.color_reduction.enabled = true;
        settings.color_reduction.max_colors = max_colors;
        settings.color_reduction.dithering = false;
        settings
    }

    #[test]
    fn color_deletion_applies_after_quantization_only_inside_polygon_and_recounts_palette() {
        const BLACK: [u8; 4] = [20, 20, 20, 255];
        const RED: [u8; 4] = [200, 40, 40, 255];
        const GRAY: [u8; 4] = [150, 150, 150, 255];

        let mut image = RgbaImage::from_pixel(12, 10, Rgba([0, 0, 0, 0]));
        for y in 1..3 {
            for x in 1..5 {
                image.put_pixel(x, y, Rgba(GRAY));
                image.put_pixel(x + 6, y, Rgba(BLACK));
            }
        }
        for x in 1..4 {
            image.put_pixel(x, 3, Rgba(RED));
        }
        for y in 6..9 {
            for x in 1..11 {
                let color = if x % 2 == 0 { GRAY } else { BLACK };
                image.put_pixel(x, y, Rgba(color));
            }
        }
        let base = QuantizedBase {
            image,
            palette: vec![BLACK, GRAY, RED],
        };
        let settings = color_reduction_settings(4);
        let top_polygon = rect_polygon(0.0, 0.0, 12.0, 4.0, 12, 10);
        let gray_op = ColorDeletionOperation {
            polygon: top_polygon.clone(),
            color: GRAY,
        };

        let first = process_from_base(&base, &settings, std::slice::from_ref(&gray_op)).unwrap();
        assert_eq!(first.image.get_pixel(1, 1)[3], 0);
        assert_eq!(first.image.get_pixel(4, 2)[3], 0);
        assert_eq!(*first.image.get_pixel(7, 1), Rgba(BLACK));
        assert_eq!(*first.image.get_pixel(1, 3), Rgba(RED));
        assert_eq!(*first.image.get_pixel(2, 6), Rgba(GRAY));
        assert_eq!(*first.image.get_pixel(10, 8), Rgba(GRAY));
        let count_for = |processed: &ProcessedImage, rgba: [u8; 4]| {
            processed
                .palette
                .iter()
                .find(|entry| entry.rgba == rgba)
                .map(|entry| entry.pixel_count)
        };
        assert_eq!(count_for(&first, GRAY), Some(15));
        assert_eq!(count_for(&first, BLACK), Some(23));
        assert_eq!(count_for(&first, RED), Some(3));
        assert_eq!(first.visible_color_count, first.palette.len() as u32);

        let red_op = ColorDeletionOperation {
            polygon: top_polygon,
            color: RED,
        };
        let second = process_from_base(&base, &settings, &[gray_op, red_op]).unwrap();
        assert_eq!(second.image.get_pixel(1, 3)[3], 0);
        assert_eq!(*second.image.get_pixel(7, 1), Rgba(BLACK));
        assert_eq!(count_for(&second, RED), None);
        assert_eq!(count_for(&second, GRAY), Some(15));
        assert!(second.palette.iter().all(|entry| entry.pixel_count > 0));
    }

    #[test]
    fn color_deletion_without_matches_or_similar_palette_color_keeps_result_intact() {
        const GRAY: [u8; 4] = [150, 150, 150, 255];
        const NEAR_GRAY: [u8; 4] = [152, 152, 152, 255];
        let base = QuantizedBase {
            image: RgbaImage::from_pixel(6, 4, Rgba(NEAR_GRAY)),
            palette: vec![NEAR_GRAY],
        };
        let settings = color_reduction_settings(4);
        let whole = rect_polygon(0.0, 0.0, 6.0, 4.0, 6, 4);
        let op = ColorDeletionOperation {
            polygon: whole,
            color: GRAY,
        };
        let processed = process_from_base(&base, &settings, &[op]).unwrap();
        assert_eq!(processed.image, base.image);
        assert_eq!(processed.palette.len(), 1);
        assert_eq!(processed.palette[0].rgba, NEAR_GRAY);
        assert_eq!(processed.palette[0].pixel_count, 24);
    }

    #[test]
    fn quantized_result_removes_selected_palette_color_and_updates_palette_and_counts() {
        let mut original = RgbaImage::from_pixel(12, 12, Rgba([0, 0, 0, 0]));
        for y in 0..6 {
            for x in 0..6 {
                original.put_pixel(x, y, Rgba([15, 15, 15, 255]));
            }
            for x in 6..12 {
                original.put_pixel(x, y, Rgba([200, 40, 40, 255]));
            }
        }
        for y in 6..12 {
            for x in 0..12 {
                original.put_pixel(x, y, Rgba([225, 225, 225, 255]));
            }
        }
        let settings = color_reduction_settings(3);
        let base = build_quantized_base(&original, &settings, None).expect("base válida");
        let target = base.palette[0];
        let op = ColorDeletionOperation {
            polygon: rect_polygon(0.0, 0.0, 12.0, 12.0, 12, 12),
            color: target,
        };
        let processed =
            process_image_with_edits(&original, &settings, None, std::slice::from_ref(&op))
                .unwrap();
        assert!(
            processed
                .image
                .pixels()
                .all(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]] != target || pixel[3] == 0)
        );
        assert!(processed.palette.iter().all(|entry| entry.rgba != target));
        assert!(processed.palette.iter().all(|entry| entry.pixel_count > 0));
        let visible_pixels: u32 = processed
            .image
            .pixels()
            .filter(|pixel| pixel[3] > 0)
            .count() as u32;
        let accounted: u32 = processed
            .palette
            .iter()
            .map(|entry| entry.pixel_count)
            .sum();
        assert_eq!(accounted, visible_pixels);
        assert_eq!(
            processed.visible_color_count as usize,
            processed.palette.len()
        );
    }

    #[test]
    fn color_deletions_reapply_after_reprocessing_with_same_quantized_colors() {
        let mut original = RgbaImage::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
        for y in 0..8 {
            for x in 0..8 {
                let color = if x < 4 {
                    [20, 20, 20, 255]
                } else {
                    [210, 60, 60, 255]
                };
                original.put_pixel(x, y, Rgba(color));
            }
        }
        let settings = color_reduction_settings(2);
        let base = build_quantized_base(&original, &settings, None).expect("base válida");
        let target = base.palette[0];
        let op = ColorDeletionOperation {
            polygon: rect_polygon(0.0, 0.0, 8.0, 8.0, 8, 8),
            color: target,
        };
        let first = process_from_base(&base, &settings, std::slice::from_ref(&op)).unwrap();

        let mut changed_settings = settings.clone();
        changed_settings.background.tolerance = 20;
        let rebuilt = build_quantized_base(&original, &changed_settings, None).unwrap();
        assert_eq!(rebuilt.palette, base.palette);
        let second = process_from_base(&rebuilt, &changed_settings, &[op]).unwrap();
        assert_eq!(first.image, second.image);
        assert_eq!(first.palette, second.palette);
    }

    #[test]
    fn png_logo_roundtrip_local_color_deletion_updates_real_preview() {
        use std::io::Cursor;

        use crate::image_processing::decode::decode_bytes;
        use crate::image_processing::preview::{PreviewResampling, build_preview_with};
        use image::{DynamicImage, ImageFormat};

        const GRAY: [u8; 4] = [150, 150, 150, 255];
        const BLACK: [u8; 4] = [20, 20, 20, 255];
        const RED: [u8; 4] = [200, 40, 40, 255];

        let mut logo = RgbaImage::from_pixel(40, 30, Rgba([0, 0, 0, 0]));
        for y in 2..12 {
            for x in 2..18 {
                logo.put_pixel(x, y, Rgba(GRAY));
            }
            for x in 22..38 {
                logo.put_pixel(x, y, Rgba(BLACK));
            }
        }
        for y in 10..12 {
            for x in 4..10 {
                logo.put_pixel(x, y, Rgba(RED));
            }
        }
        for y in 18..28 {
            for x in 4..36 {
                let color = if y == 18 || y == 27 || x == 4 || x == 35 {
                    BLACK
                } else {
                    GRAY
                };
                logo.put_pixel(x, y, Rgba(color));
            }
        }

        let mut png = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(logo.clone())
            .write_to(&mut png, ImageFormat::Png)
            .unwrap();
        let decoded = decode_bytes(png.get_ref()).expect("PNG válido");

        let settings = color_reduction_settings(3);
        let base = build_quantized_base(&decoded.pixels, &settings, None).expect("base válida");
        let letter_color = *base.image.get_pixel(3, 3);
        let drawing_color = *base.image.get_pixel(5, 20);
        assert_eq!(letter_color, drawing_color);
        let target = [
            letter_color[0],
            letter_color[1],
            letter_color[2],
            letter_color[3],
        ];

        let top_polygon = rect_polygon(0.0, 0.0, 40.0, 15.0, 40, 30);
        let operation = ColorDeletionOperation {
            polygon: top_polygon,
            color: target,
        };
        let processed =
            process_from_base(&base, &settings, std::slice::from_ref(&operation)).unwrap();
        let preview = build_preview_with(&processed.image, 20, PreviewResampling::Nearest).unwrap();
        let preview_image = image::load_from_memory(&preview.png).unwrap().to_rgba8();
        assert_eq!((preview.width, preview.height), (20, 15));

        // Coordenada superior de una letra gris (sin gris tras eliminar).
        let top_sample = preview_image.get_pixel(3, 2);
        assert_eq!(top_sample[3], 0);
        // Coordenada inferior del dibujo: conserva el gris exacto de la paleta.
        let mut found_drawing_gray = false;
        for y in 9..14 {
            for x in 2..18 {
                let pixel = preview_image.get_pixel(x, y);
                if [pixel[0], pixel[1], pixel[2], pixel[3]] == target {
                    found_drawing_gray = true;
                }
            }
        }
        assert!(found_drawing_gray);
        // La preview por vecino más cercano no inventa colores fuera de la paleta.
        for pixel in preview_image.pixels() {
            if pixel[3] == 0 {
                continue;
            }
            let rgba = [pixel[0], pixel[1], pixel[2], pixel[3]];
            assert!(
                processed.palette.iter().any(|entry| entry.rgba == rgba),
                "color ajeno a la paleta en la preview: {rgba:?}"
            );
        }
        assert!(
            processed.palette.iter().any(|entry| entry.rgba == target),
            "el gris debe seguir en la paleta por el dibujo exterior"
        );
    }
}
