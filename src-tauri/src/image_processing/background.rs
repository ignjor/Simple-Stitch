use std::collections::VecDeque;

use image::RgbaImage;

use crate::image_processing::color::{color_distance, tolerance_threshold};
use crate::image_processing::error::ImageProcessingError;

/// Color RGB de muestra tomado de la imagen original.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampledColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub alpha: u8,
    pub pixel_x: u32,
    pub pixel_y: u32,
}

/// Elimina el fondo conectado a los bordes de la imagen (flood fill).
///
/// Un píxel coincide con el fondo si es totalmente transparente o si su
/// distancia ponderada al color de muestra es menor o igual que la tolerancia
/// indicada (0..=100). Solo se vuelven transparentes los píxeles alcanzables
/// desde algún borde a través de píxeles que coinciden; las zonas interiores
/// desconectadas conservan su color y su alfa.
pub fn remove_background_connected_to_borders(
    image: &mut RgbaImage,
    sample: [u8; 3],
    tolerance: u8,
) {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return;
    }

    let threshold = tolerance_threshold(tolerance);
    let total = (width as usize) * (height as usize);
    let mut visited = vec![false; total];
    let mut queue: VecDeque<(u32, u32)> = VecDeque::new();

    for x in 0..width {
        try_seed(image, sample, threshold, &mut visited, &mut queue, x, 0);
        try_seed(
            image,
            sample,
            threshold,
            &mut visited,
            &mut queue,
            x,
            height - 1,
        );
    }
    for y in 0..height {
        try_seed(image, sample, threshold, &mut visited, &mut queue, 0, y);
        try_seed(
            image,
            sample,
            threshold,
            &mut visited,
            &mut queue,
            width - 1,
            y,
        );
    }

    while let Some((x, y)) = queue.pop_front() {
        image.get_pixel_mut(x, y)[3] = 0;

        let neighbors = [
            (x.wrapping_sub(1), y, x > 0),
            (x + 1, y, x + 1 < width),
            (x, y.wrapping_sub(1), y > 0),
            (x, y + 1, y + 1 < height),
        ];
        for (next_x, next_y, in_bounds) in neighbors {
            if !in_bounds {
                continue;
            }
            let index = (next_y as usize) * (width as usize) + next_x as usize;
            if visited[index] {
                continue;
            }
            if pixel_matches(image, next_x, next_y, sample, threshold) {
                visited[index] = true;
                queue.push_back((next_x, next_y));
            }
        }
    }
}

fn pixel_matches(image: &RgbaImage, x: u32, y: u32, sample: [u8; 3], threshold: f32) -> bool {
    let pixel = image.get_pixel(x, y);
    pixel[3] == 0 || color_distance([pixel[0], pixel[1], pixel[2]], sample) <= threshold
}

fn try_seed(
    image: &RgbaImage,
    sample: [u8; 3],
    threshold: f32,
    visited: &mut [bool],
    queue: &mut VecDeque<(u32, u32)>,
    x: u32,
    y: u32,
) {
    let (width, _) = image.dimensions();
    let index = (y as usize) * (width as usize) + x as usize;
    if visited[index] || !pixel_matches(image, x, y, sample, threshold) {
        return;
    }
    visited[index] = true;
    queue.push_back((x, y));
}

/// Toma una muestra de color de la imagen original en coordenadas normalizadas.
///
/// `normalized_x` y `normalized_y` deben estar en 0.0..=1.0 y ser finitos.
pub fn sample_color_at(
    image: &RgbaImage,
    normalized_x: f32,
    normalized_y: f32,
) -> Result<SampledColor, ImageProcessingError> {
    if !normalized_x.is_finite() || !normalized_y.is_finite() {
        return Err(ImageProcessingError::InvalidSample(
            "las coordenadas deben ser números finitos".to_string(),
        ));
    }
    if !(0.0..=1.0).contains(&normalized_x) || !(0.0..=1.0).contains(&normalized_y) {
        return Err(ImageProcessingError::InvalidSample(
            "las coordenadas deben estar entre 0 y 1".to_string(),
        ));
    }
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Err(ImageProcessingError::InvalidSample(
            "la imagen no tiene dimensiones".to_string(),
        ));
    }

    let pixel_x = ((normalized_x * width as f32).floor() as u32).min(width - 1);
    let pixel_y = ((normalized_y * height as f32).floor() as u32).min(height - 1);
    let pixel = image.get_pixel(pixel_x, pixel_y);

    Ok(SampledColor {
        r: pixel[0],
        g: pixel[1],
        b: pixel[2],
        alpha: pixel[3],
        pixel_x,
        pixel_y,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn white_square_with_interior_dot() -> RgbaImage {
        let mut image = RgbaImage::new(5, 5);
        for pixel in image.pixels_mut() {
            *pixel = Rgba([255, 255, 255, 255]);
        }
        for y in 1..4 {
            for x in 1..4 {
                image.put_pixel(x, y, Rgba([0, 0, 0, 255]));
            }
        }
        image.put_pixel(2, 2, Rgba([255, 255, 255, 255]));
        image
    }

    #[test]
    fn removes_background_connected_to_borders() {
        let mut image = white_square_with_interior_dot();
        remove_background_connected_to_borders(&mut image, [255, 255, 255], 0);

        assert_eq!(image.get_pixel(0, 0)[3], 0);
        assert_eq!(image.get_pixel(4, 4)[3], 0);
        assert_eq!(image.get_pixel(1, 1)[3], 255);
    }

    #[test]
    fn preserves_disconnected_interior_regions_with_same_color() {
        let mut image = white_square_with_interior_dot();
        remove_background_connected_to_borders(&mut image, [255, 255, 255], 0);

        assert_eq!(*image.get_pixel(2, 2), Rgba([255, 255, 255, 255]));
    }

    #[test]
    fn tolerance_controls_which_near_colors_are_removed() {
        let mut image = RgbaImage::new(3, 3);
        for pixel in image.pixels_mut() {
            *pixel = Rgba([250, 250, 250, 255]);
        }
        image.put_pixel(1, 1, Rgba([20, 20, 20, 255]));

        let mut strict = image.clone();
        remove_background_connected_to_borders(&mut strict, [255, 255, 255], 0);
        assert_eq!(strict.get_pixel(0, 0)[3], 255);

        let mut tolerant = image;
        remove_background_connected_to_borders(&mut tolerant, [255, 255, 255], 5);
        assert_eq!(tolerant.get_pixel(0, 0)[3], 0);
        assert_eq!(tolerant.get_pixel(1, 1)[3], 255);
    }

    #[test]
    fn sampling_maps_normalized_coordinates_to_original_pixels() {
        let mut image = RgbaImage::new(4, 2);
        for pixel in image.pixels_mut() {
            *pixel = Rgba([10, 20, 30, 255]);
        }
        image.put_pixel(3, 1, Rgba([200, 100, 50, 128]));

        let sample = sample_color_at(&image, 0.99, 0.99).expect("muestra válida");
        assert_eq!((sample.pixel_x, sample.pixel_y), (3, 1));
        assert_eq!(
            (sample.r, sample.g, sample.b, sample.alpha),
            (200, 100, 50, 128)
        );
    }

    #[test]
    fn sampling_rejects_out_of_range_coordinates() {
        let image = RgbaImage::new(2, 2);
        assert!(sample_color_at(&image, -0.1, 0.5).is_err());
        assert!(sample_color_at(&image, 0.5, 1.1).is_err());
        assert!(sample_color_at(&image, f32::NAN, 0.5).is_err());
    }
}
