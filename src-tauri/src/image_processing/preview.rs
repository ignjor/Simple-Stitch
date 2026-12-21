use image::codecs::png::{CompressionType, FilterType as PngFilterType, PngEncoder};
use image::imageops::{self, FilterType};
use image::{ExtendedColorType, ImageEncoder, RgbaImage};

use crate::image_processing::error::ImageProcessingError;

/// Lado mayor máximo de las previsualizaciones servidas al WebView.
pub const PREVIEW_MAX_DIMENSION: u32 = 1024;

/// Vista previa codificada en PNG. Se sirve por protocolo local en memoria,
/// nunca como buffer JSON ni como ruta de archivo del usuario.
pub struct PreviewImage {
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Calcula las dimensiones de la vista previa conservando la proporción.
///
/// Es determinista y se usa igual para el original y para el resultado, de
/// modo que ambas vistas comparten dimensiones y encuadre en la comparación.
pub fn preview_dimensions(width: u32, height: u32, max_dimension: u32) -> (u32, u32) {
    if width == 0 || height == 0 {
        return (width, height);
    }
    let max_dimension = max_dimension.max(1);
    if width <= max_dimension && height <= max_dimension {
        return (width, height);
    }
    let scale = max_dimension as f32 / width.max(height) as f32;
    let target_width = ((width as f32 * scale).round() as u32).max(1);
    let target_height = ((height as f32 * scale).round() as u32).max(1);
    (target_width, target_height)
}

/// Reduce la imagen a la resolución de vista previa y la codifica en PNG.
pub fn build_preview(
    image: &RgbaImage,
    max_dimension: u32,
) -> Result<PreviewImage, ImageProcessingError> {
    let (target_width, target_height) =
        preview_dimensions(image.width(), image.height(), max_dimension);
    let resized = if target_width == image.width() && target_height == image.height() {
        image.clone()
    } else {
        imageops::resize(image, target_width, target_height, FilterType::Triangle)
    };
    let png = encode_png(&resized)?;
    Ok(PreviewImage {
        png,
        width: target_width,
        height: target_height,
    })
}

fn encode_png(image: &RgbaImage) -> Result<Vec<u8>, ImageProcessingError> {
    let mut bytes = Vec::new();
    let encoder =
        PngEncoder::new_with_quality(&mut bytes, CompressionType::Fast, PngFilterType::Adaptive);
    encoder
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(|error| {
            ImageProcessingError::Processing(format!(
                "no se pudo codificar la vista previa: {error}"
            ))
        })?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn preview_dimensions_preserve_aspect_ratio() {
        assert_eq!(preview_dimensions(2048, 1024, 1024), (1024, 512));
        assert_eq!(preview_dimensions(512, 1024, 1024), (512, 1024));
        assert_eq!(preview_dimensions(300, 200, 1024), (300, 200));
    }

    #[test]
    fn build_preview_produces_decodable_png_with_alpha() {
        let mut image = RgbaImage::from_pixel(40, 20, Rgba([10, 20, 30, 255]));
        image.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
        let preview = build_preview(&image, 20).expect("preview válida");
        assert_eq!((preview.width, preview.height), (20, 10));
        let decoded = image::load_from_memory(&preview.png).expect("PNG decodificable");
        assert_eq!((decoded.width(), decoded.height()), (20, 10));
    }
}
