use image::{Rgba, RgbaImage};
use libimgquant::RGBA;

use crate::image_processing::error::ImageProcessingError;

/// Resultado de la reducción de colores.
pub struct QuantizedImage {
    /// Imagen reconstruida con los colores de la paleta; conserva el alfa.
    pub pixels: RgbaImage,
    /// Paleta completa devuelta por el cuantizador (incluye entradas con alfa).
    pub palette: Vec<[u8; 4]>,
    /// Número de colores visibles (entradas con alfa mayor que cero).
    pub visible_color_count: u32,
}

/// Reduce la paleta de la imagen RGBA usando `libimgquant`.
///
/// - `max_colors` debe estar entre 2 y 256.
/// - El dithering está desactivado por defecto; si se activa se aplica
///   Floyd-Steinberg a nivel 1.0.
/// - Los píxeles totalmente transparentes se fuerzan a alfa 0 tras el
///   remapeo para que la transparencia nunca se confunda con un color de hilo.
/// - El canal alfa de los píxeles semitransparentes se conserva desde la
///   paleta cuantizada.
pub fn quantize_image(
    image: &RgbaImage,
    max_colors: u32,
    dithering: bool,
) -> Result<QuantizedImage, ImageProcessingError> {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Err(ImageProcessingError::Quantization(
            "la imagen no tiene dimensiones".to_string(),
        ));
    }

    let pixels: Vec<RGBA> = image
        .pixels()
        .map(|pixel| RGBA::new(pixel[0], pixel[1], pixel[2], pixel[3]))
        .collect();

    let mut attributes = libimgquant::new();
    attributes
        .set_max_colors(max_colors)
        .map_err(map_quantization_error)?;

    let mut quantized_image = attributes
        .new_image(pixels, width as usize, height as usize, 0.0)
        .map_err(map_quantization_error)?;

    let mut result = attributes
        .quantize(&mut quantized_image)
        .map_err(map_quantization_error)?;

    result
        .set_dithering_level(if dithering { 1.0 } else { 0.0 })
        .map_err(map_quantization_error)?;

    let (palette, indices) = result
        .remapped(&mut quantized_image)
        .map_err(map_quantization_error)?;

    if indices.len() != (width as usize) * (height as usize) {
        return Err(ImageProcessingError::Quantization(
            "el tamaño de los índices no coincide con la imagen".to_string(),
        ));
    }
    if palette.is_empty() {
        return Err(ImageProcessingError::Quantization(
            "el cuantizador devolvió una paleta vacía".to_string(),
        ));
    }

    let mut output = RgbaImage::new(width, height);
    for (index, &palette_index) in indices.iter().enumerate() {
        let x = (index as u32) % width;
        let y = (index as u32) / width;
        if image.get_pixel(x, y)[3] == 0 {
            output.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            continue;
        }
        let color = palette.get(palette_index as usize).ok_or_else(|| {
            ImageProcessingError::Quantization("índice de paleta fuera de rango".to_string())
        })?;
        output.put_pixel(x, y, Rgba([color.r, color.g, color.b, color.a]));
    }

    let palette_entries: Vec<[u8; 4]> = palette
        .iter()
        .map(|color| [color.r, color.g, color.b, color.a])
        .collect();
    let visible_color_count = palette_entries.iter().filter(|color| color[3] > 0).count() as u32;

    Ok(QuantizedImage {
        pixels: output,
        palette: palette_entries,
        visible_color_count,
    })
}

fn map_quantization_error(error: libimgquant::Error) -> ImageProcessingError {
    ImageProcessingError::Quantization(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn four_color_image_with_transparency() -> RgbaImage {
        let colors = [
            [255, 0, 0, 255],
            [0, 180, 0, 255],
            [0, 0, 255, 255],
            [255, 255, 0, 255],
        ];
        let mut image = RgbaImage::new(16, 16);
        for y in 0..16 {
            for x in 0..16 {
                if y >= 12 {
                    image.put_pixel(x, y, Rgba([0, 0, 0, 0]));
                } else {
                    let index = ((x / 4) + (y / 4) * 4) as usize % colors.len();
                    image.put_pixel(x, y, Rgba(colors[index]));
                }
            }
        }
        image
    }

    #[test]
    fn respects_maximum_visible_colors_and_keeps_transparency() {
        let image = four_color_image_with_transparency();
        let result = quantize_image(&image, 3, false).expect("cuantización válida");
        assert!(result.palette.len() <= 3);
        assert!(result.visible_color_count <= 3);
        assert_eq!(result.pixels.get_pixel(0, 15)[3], 0);
        assert_eq!(result.pixels.get_pixel(0, 0)[3], 255);
    }

    #[test]
    fn opaque_pixels_come_from_quantized_palette() {
        let image = four_color_image_with_transparency();
        let result = quantize_image(&image, 4, false).expect("cuantización válida");
        for y in 0..12 {
            for x in 0..16 {
                let pixel = result.pixels.get_pixel(x, y);
                let color = [pixel[0], pixel[1], pixel[2], pixel[3]];
                assert!(result.palette.contains(&color));
            }
        }
    }

    #[test]
    fn rejects_invalid_max_color_range() {
        let image = four_color_image_with_transparency();
        assert!(quantize_image(&image, 1, false).is_err());
        assert!(quantize_image(&image, 300, false).is_err());
    }
}
