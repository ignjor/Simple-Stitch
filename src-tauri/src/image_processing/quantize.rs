use std::collections::HashMap;

use image::{Rgba, RgbaImage};
use libimgquant::RGBA;

use crate::image_processing::error::ImageProcessingError;

/// Resultado de la reducción de colores.
pub struct QuantizedImage {
    /// Imagen reconstruida con los colores de la paleta; conserva el alfa.
    pub pixels: RgbaImage,
    /// Colores visibles de la paleta que realmente aparecen en el resultado a
    /// resolución completa, en el orden de la paleta del cuantizador.
    pub palette: Vec<[u8; 4]>,
}

/// Color visible de la paleta final con su recuento real de píxeles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteEntry {
    pub rgba: [u8; 4],
    pub pixel_count: u32,
}

/// Recuenta los colores visibles de una imagen final.
///
/// El orden se conserva a partir de `preferred_order` (la paleta base del
/// cuantizador) para que los colores restantes mantengan su posición estable.
/// Si apareciera algún color fuera de ese orden se añade al final ordenado de
/// forma determinista. Los píxeles con alfa 0 nunca generan entrada.
pub fn collect_palette_stats(image: &RgbaImage, preferred_order: &[[u8; 4]]) -> Vec<PaletteEntry> {
    let mut counts: HashMap<[u8; 4], u32> = HashMap::new();
    for pixel in image.pixels() {
        if pixel[3] == 0 {
            continue;
        }
        let rgba = [pixel[0], pixel[1], pixel[2], pixel[3]];
        *counts.entry(rgba).or_insert(0) += 1;
    }

    let mut entries = Vec::with_capacity(counts.len());
    for &rgba in preferred_order {
        if let Some(pixel_count) = counts.remove(&rgba) {
            entries.push(PaletteEntry { rgba, pixel_count });
        }
    }
    let mut extras: Vec<[u8; 4]> = counts.keys().copied().collect();
    extras.sort_unstable();
    for rgba in extras {
        if let Some(pixel_count) = counts.get(&rgba) {
            entries.push(PaletteEntry {
                rgba,
                pixel_count: *pixel_count,
            });
        }
    }
    entries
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
    let mut used_palette_indices = vec![false; palette.len()];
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
        if color.a > 0 {
            used_palette_indices[palette_index as usize] = true;
        }
    }

    // La paleta expuesta corresponde al resultado real: solo colores visibles
    // que aparecen al menos en un píxel de la imagen cuantizada.
    let mut palette_entries: Vec<[u8; 4]> = Vec::new();
    for (palette_index, color) in palette.iter().enumerate() {
        if !used_palette_indices[palette_index] || color.a == 0 {
            continue;
        }
        let entry = [color.r, color.g, color.b, color.a];
        if !palette_entries.contains(&entry) {
            palette_entries.push(entry);
        }
    }
    Ok(QuantizedImage {
        pixels: output,
        palette: palette_entries,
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
        assert!(!result.palette.is_empty());
        assert!(result.palette.len() <= 3);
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

    #[test]
    fn palette_and_count_match_the_real_quantized_result() {
        let image = four_color_image_with_transparency();
        let result = quantize_image(&image, 4, false).expect("cuantización válida");

        let mut used_visible_colors: Vec<[u8; 4]> = Vec::new();
        for pixel in result.pixels.pixels() {
            if pixel[3] == 0 {
                continue;
            }
            let color = [pixel[0], pixel[1], pixel[2], pixel[3]];
            if !used_visible_colors.contains(&color) {
                used_visible_colors.push(color);
            }
        }

        assert_eq!(result.palette.len(), used_visible_colors.len());
        for color in &result.palette {
            assert!(used_visible_colors.contains(color));
        }
        for color in &used_visible_colors {
            assert!(result.palette.contains(color));
        }
    }

    #[test]
    fn palette_stats_follow_preferred_order_and_ignore_transparency() {
        const RED: [u8; 4] = [255, 0, 0, 255];
        const BLUE: [u8; 4] = [0, 0, 255, 255];
        const GREEN: [u8; 4] = [0, 180, 0, 255];
        let mut image = RgbaImage::from_pixel(4, 2, Rgba([0, 0, 0, 0]));
        image.put_pixel(0, 0, Rgba(RED));
        image.put_pixel(1, 0, Rgba(RED));
        image.put_pixel(2, 0, Rgba(BLUE));
        image.put_pixel(3, 0, Rgba(GREEN));
        image.put_pixel(0, 1, Rgba(RED));

        let stats = collect_palette_stats(&image, &[BLUE, [9, 9, 9, 255], RED]);
        assert_eq!(
            stats,
            vec![
                PaletteEntry {
                    rgba: BLUE,
                    pixel_count: 1
                },
                PaletteEntry {
                    rgba: RED,
                    pixel_count: 3
                },
                PaletteEntry {
                    rgba: GREEN,
                    pixel_count: 1
                },
            ]
        );
    }
}
