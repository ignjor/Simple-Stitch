//! Máscara de correcciones manuales y selección de regiones.
//!
//! La máscara es editable y no destructiva: no sustituye a la imagen original,
//! que permanece inmutable en el `ImageStore`. Cada píxel de la máscara tiene
//! uno de tres estados:
//!
//! - `EDIT_NONE`: sin corrección; el pipeline decide según los ajustes.
//! - `EDIT_ERASE`: el píxel se vuelve transparente.
//! - `EDIT_RESTORE`: el píxel recupera exactamente su valor original (RGB y
//!   alfa), incluida la transparencia original.
//!
//! Las selecciones de región escriben `EDIT_ERASE` sobre la región conectada
//! que coincide con el color de la semilla dentro de la tolerancia. Se usa
//! conectividad 4 para no atravesar contornos por contacto diagonal y se
//! compara cada píxel con el color de la semilla, no con el vecino, para que la
//! selección no se extienda por degradados o bordes antialias.

use image::{Rgba, RgbaImage};

use crate::image_processing::background::flood_fill_from;
use crate::image_processing::color::{color_distance, tolerance_threshold};
use crate::image_processing::error::ImageProcessingError;

/// Píxel sin corrección manual.
pub const EDIT_NONE: u8 = 0;
/// Píxel forzado a transparente (región seleccionada o goma).
pub const EDIT_ERASE: u8 = 1;
/// Píxel restaurado desde la imagen original.
pub const EDIT_RESTORE: u8 = 2;

/// Máscara de correcciones alineada con la imagen original a resolución completa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectionMask {
    width: u32,
    height: u32,
    states: Vec<u8>,
}

impl CorrectionMask {
    /// Crea una máscara vacía (todas las celdas en `EDIT_NONE`).
    pub fn new(width: u32, height: u32) -> Self {
        let total = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            states: vec![EDIT_NONE; total],
        }
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    #[cfg(test)]
    pub fn state_at(&self, x: u32, y: u32) -> u8 {
        let index = (y as usize) * (self.width as usize) + x as usize;
        self.states.get(index).copied().unwrap_or(EDIT_NONE)
    }

    pub(crate) fn state_at_index(&self, index: usize) -> u8 {
        self.states[index]
    }

    pub(crate) fn set_state_at_index(&mut self, index: usize, state: u8) {
        self.states[index] = state;
    }

    /// Aplica las correcciones sobre la copia de trabajo.
    ///
    /// - `EDIT_ERASE` deja el píxel transparente (`[0, 0, 0, 0]`).
    /// - `EDIT_RESTORE` copia el píxel exacto de la imagen original, sin
    ///   reconstrucciones ni colores artificiales, respetando su alfa.
    pub fn apply_to_image(
        &self,
        original: &RgbaImage,
        working: &mut RgbaImage,
    ) -> Result<(), ImageProcessingError> {
        if original.dimensions() != working.dimensions()
            || self.dimensions() != original.dimensions()
        {
            return Err(ImageProcessingError::Processing(
                "las dimensiones de la máscara no coinciden con la imagen".to_string(),
            ));
        }

        for (index, &state) in self.states.iter().enumerate() {
            if state == EDIT_NONE {
                continue;
            }
            let x = (index as u32) % self.width;
            let y = (index as u32) / self.width;
            match state {
                EDIT_ERASE => working.put_pixel(x, y, Rgba([0, 0, 0, 0])),
                EDIT_RESTORE => working.put_pixel(x, y, *original.get_pixel(x, y)),
                _ => {}
            }
        }

        Ok(())
    }
}

/// Valida un punto en coordenadas normalizadas 0..=1 y finitas.
pub fn validate_normalized_point(x: f32, y: f32) -> Result<(), ImageProcessingError> {
    if !x.is_finite() || !y.is_finite() {
        return Err(ImageProcessingError::InvalidEdit(
            "las coordenadas deben ser números finitos".to_string(),
        ));
    }
    if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return Err(ImageProcessingError::InvalidEdit(
            "las coordenadas deben estar entre 0 y 1".to_string(),
        ));
    }
    Ok(())
}

/// Calcula los índices de la región conectada que se eliminaría al hacer clic
/// en `(normalized_x, normalized_y)` sobre la imagen base que se está viendo.
///
/// El color de referencia es el píxel de la semilla. Solo se incluyen píxeles
/// con alfa mayor que cero y distancia de color dentro de la tolerancia; los
/// píxeles transparentes (originales, ya eliminados o pintados con la goma) no
/// forman parte de la región ni sirven de puente.
pub fn select_region_indices(
    image: &RgbaImage,
    normalized_x: f32,
    normalized_y: f32,
    tolerance: u8,
) -> Result<Vec<u32>, ImageProcessingError> {
    validate_normalized_point(normalized_x, normalized_y)?;
    if tolerance > 100 {
        return Err(ImageProcessingError::InvalidEdit(
            "la tolerancia debe estar entre 0 y 100".to_string(),
        ));
    }

    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Ok(Vec::new());
    }

    let seed_x = ((normalized_x * width as f32).floor() as u32).min(width - 1);
    let seed_y = ((normalized_y * height as f32).floor() as u32).min(height - 1);
    let seed_pixel = image.get_pixel(seed_x, seed_y);
    if seed_pixel[3] == 0 {
        return Ok(Vec::new());
    }

    let seed_color = [seed_pixel[0], seed_pixel[1], seed_pixel[2]];
    let threshold = tolerance_threshold(tolerance);
    let indices = flood_fill_from(width, height, &[(seed_x, seed_y)], &mut |x, y| {
        let pixel = image.get_pixel(x, y);
        pixel[3] > 0 && color_distance([pixel[0], pixel[1], pixel[2]], seed_color) <= threshold
    });
    Ok(indices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbaImage;

    fn white_with_dark_square() -> RgbaImage {
        let mut image = RgbaImage::new(9, 9);
        for pixel in image.pixels_mut() {
            *pixel = Rgba([255, 255, 255, 255]);
        }
        for y in 2..7 {
            for x in 2..7 {
                image.put_pixel(x, y, Rgba([20, 20, 20, 255]));
            }
        }
        for y in 3..6 {
            for x in 3..6 {
                image.put_pixel(x, y, Rgba([255, 255, 255, 255]));
            }
        }
        image
    }

    #[test]
    fn selection_fills_interior_region_without_crossing_the_contour() {
        let image = white_with_dark_square();
        let region = select_region_indices(&image, 4.5 / 9.0, 4.5 / 9.0, 4).expect("región válida");
        assert_eq!(region.len(), 9);
        for index in region {
            let x = index % 9;
            let y = index / 9;
            assert!((3..6).contains(&x) && (3..6).contains(&y));
        }
    }

    #[test]
    fn selection_respects_tolerance_and_keeps_antialias_pixels() {
        let mut image = white_with_dark_square();
        // Píxel antialias gris en la frontera del hueco interior.
        image.put_pixel(3, 3, Rgba([210, 210, 210, 255]));

        let strict =
            select_region_indices(&image, 4.5 / 9.0, 4.5 / 9.0, 10).expect("región válida");
        assert!(!strict.contains(&(3 * 9 + 3)));
        assert_eq!(strict.len(), 8);

        let tolerant =
            select_region_indices(&image, 4.5 / 9.0, 4.5 / 9.0, 30).expect("región válida");
        assert!(tolerant.contains(&(3 * 9 + 3)));
        // El contorno oscuro sigue fuera incluso con tolerancia alta.
        assert!(!tolerant.contains(&(2 * 9 + 2)));
    }

    #[test]
    fn selection_does_not_bridge_across_transparent_pixels() {
        let mut image = RgbaImage::from_pixel(7, 3, Rgba([255, 255, 255, 255]));
        for y in 0..3 {
            image.put_pixel(3, y, Rgba([0, 0, 0, 0]));
        }
        let region = select_region_indices(&image, 0.5 / 7.0, 1.5 / 3.0, 0).expect("región válida");
        assert_eq!(region.len(), 9);
        for index in &region {
            assert!((*index % 7) < 3);
        }
    }

    #[test]
    fn transparent_seed_selects_nothing() {
        let mut image = RgbaImage::from_pixel(3, 3, Rgba([255, 255, 255, 255]));
        image.put_pixel(1, 1, Rgba([0, 0, 0, 0]));
        let region = select_region_indices(&image, 0.5, 0.5, 10).expect("consulta válida");
        assert!(region.is_empty());
    }

    #[test]
    fn selection_does_not_cross_pixels_already_erased_in_the_mask() {
        let mut image = RgbaImage::from_pixel(7, 3, Rgba([255, 255, 255, 255]));
        for y in 0..3 {
            image.put_pixel(3, y, Rgba([0, 0, 0, 0]));
        }
        let region = select_region_indices(&image, 0.5 / 7.0, 1.5 / 3.0, 0).expect("región válida");
        assert_eq!(region.len(), 9);
        for index in &region {
            assert!((*index % 7) < 3);
        }
    }

    #[test]
    fn mask_application_erases_and_restores_exact_pixels() {
        let original = RgbaImage::from_fn(2, 2, |x, y| {
            Rgba([
                (x * 10) as u8,
                (y * 20) as u8,
                40,
                if x == 0 { 255 } else { 96 },
            ])
        });
        let mut mask = CorrectionMask::new(2, 2);
        mask.set_state_at_index(0, EDIT_ERASE);
        mask.set_state_at_index(3, EDIT_RESTORE);

        let mut working = RgbaImage::from_pixel(2, 2, Rgba([1, 2, 3, 255]));
        mask.apply_to_image(&original, &mut working)
            .expect("máscara compatible");

        assert_eq!(*working.get_pixel(0, 0), Rgba([0, 0, 0, 0]));
        assert_eq!(*working.get_pixel(1, 0), Rgba([1, 2, 3, 255]));
        assert_eq!(*working.get_pixel(1, 1), *original.get_pixel(1, 1));
    }

    #[test]
    fn invalid_points_and_tolerances_are_rejected() {
        let image = white_with_dark_square();
        assert!(select_region_indices(&image, f32::NAN, 0.5, 10).is_err());
        assert!(select_region_indices(&image, 1.2, 0.5, 10).is_err());
        assert!(select_region_indices(&image, 0.5, 0.5, 101).is_err());
    }
}
