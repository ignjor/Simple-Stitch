use std::io::Cursor;
use std::path::Path;

use image::{ColorType, ImageFormat, ImageReader, RgbaImage};

use crate::image_processing::error::ImageProcessingError;

/// Tamaño máximo de archivo aceptado al importar (64 MB).
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Lado máximo aceptado, en píxeles.
pub const MAX_DIMENSION: u32 = 4096;
/// Número máximo de píxeles aceptado (12 megapíxeles).
pub const MAX_PIXELS: u64 = 12_000_000;

/// Formatos de imagen admitidos en la primera fase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportedFormat {
    Png,
    Jpeg,
    WebP,
}

impl SupportedFormat {
    /// Identificador estable que se expone en los DTOs.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpeg",
            Self::WebP => "webp",
        }
    }

    /// Normaliza la extensión del archivo a un formato admitido.
    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension.to_ascii_lowercase().as_str() {
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "webp" => Some(Self::WebP),
            _ => None,
        }
    }

    /// Traduce el formato detectado por `image` a los formatos admitidos.
    pub fn from_image_format(format: ImageFormat) -> Option<Self> {
        match format {
            ImageFormat::Png => Some(Self::Png),
            ImageFormat::Jpeg => Some(Self::Jpeg),
            ImageFormat::WebP => Some(Self::WebP),
            _ => None,
        }
    }
}

/// Imagen decodificada a RGBA8 con sus metadatos.
#[derive(Debug)]
pub struct DecodedImage {
    pub format: SupportedFormat,
    pub width: u32,
    pub height: u32,
    pub has_alpha_channel: bool,
    pub has_transparent_pixels: bool,
    pub pixels: RgbaImage,
}

/// Archivo de imagen leído y decodificado desde disco.
#[derive(Debug)]
pub struct LoadedImage {
    pub file_name: String,
    pub file_size_bytes: u64,
    pub decoded: DecodedImage,
}

/// Decodifica bytes de imagen detectando el formato real por contenido.
///
/// Valida dimensiones antes de decodificar para acotar la memoria reservada.
/// No se confía únicamente en la extensión: el formato se detecta desde la
/// cabecera real del archivo.
pub fn decode_bytes(bytes: &[u8]) -> Result<DecodedImage, ImageProcessingError> {
    let format = detect_format(bytes)?;

    let header_reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| ImageProcessingError::Decode(error.to_string()))?;
    let (width, height) = header_reader
        .into_dimensions()
        .map_err(|error| ImageProcessingError::Decode(error.to_string()))?;
    validate_dimensions(width, height)?;

    let image = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| ImageProcessingError::Decode(error.to_string()))?
        .decode()
        .map_err(|error| ImageProcessingError::Decode(error.to_string()))?;

    let has_alpha_channel = matches!(
        image.color(),
        ColorType::La8
            | ColorType::La16
            | ColorType::Rgba8
            | ColorType::Rgba16
            | ColorType::Rgba32F
    );
    let pixels = image.to_rgba8();
    if pixels.width() != width || pixels.height() != height {
        return Err(ImageProcessingError::Processing(
            "las dimensiones decodificadas no coinciden con la cabecera".to_string(),
        ));
    }
    let has_transparent_pixels = pixels.pixels().any(|pixel| pixel[3] < 255);

    Ok(DecodedImage {
        format,
        width,
        height,
        has_alpha_channel,
        has_transparent_pixels,
        pixels,
    })
}

/// Lee un archivo de imagen desde disco, validando extensión, tamaño y contenido.
///
/// Devuelve un error estructurado y comprensible si la extensión no está
/// admitida, el archivo es demasiado grande, el contenido no coincide con la
/// extensión o la imagen no puede decodificarse.
pub fn load_image_file(path: &Path) -> Result<LoadedImage, ImageProcessingError> {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("imagen")
        .to_string();

    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if extension.is_empty() {
        return Err(ImageProcessingError::UnsupportedExtension {
            extension: "sin extensión".to_string(),
        });
    }
    let expected_format = SupportedFormat::from_extension(&extension).ok_or_else(|| {
        ImageProcessingError::UnsupportedExtension {
            extension: extension.clone(),
        }
    })?;

    let metadata = std::fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(ImageProcessingError::Decode(
            "la ruta seleccionada no es un archivo".to_string(),
        ));
    }
    if metadata.len() > MAX_FILE_BYTES {
        return Err(ImageProcessingError::FileTooLarge {
            max_mb: MAX_FILE_BYTES / (1024 * 1024),
        });
    }

    let bytes = std::fs::read(path)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(ImageProcessingError::FileTooLarge {
            max_mb: MAX_FILE_BYTES / (1024 * 1024),
        });
    }

    let decoded = decode_bytes(&bytes)?;
    if decoded.format != expected_format {
        return Err(ImageProcessingError::ExtensionMismatch {
            extension,
            detected: decoded.format.as_str().to_string(),
        });
    }

    Ok(LoadedImage {
        file_name,
        file_size_bytes: bytes.len() as u64,
        decoded,
    })
}

fn detect_format(bytes: &[u8]) -> Result<SupportedFormat, ImageProcessingError> {
    let format = image::guess_format(bytes)
        .map_err(|_| ImageProcessingError::Decode("formato no reconocido".to_string()))?;
    SupportedFormat::from_image_format(format).ok_or_else(|| {
        ImageProcessingError::UnsupportedFormat {
            format: format_name(format),
        }
    })
}

fn format_name(format: ImageFormat) -> String {
    match format {
        ImageFormat::Png => "png".to_string(),
        ImageFormat::Jpeg => "jpeg".to_string(),
        ImageFormat::WebP => "webp".to_string(),
        other => format!("{other:?}").to_lowercase(),
    }
}

fn validate_dimensions(width: u32, height: u32) -> Result<(), ImageProcessingError> {
    if width == 0 || height == 0 {
        return Err(ImageProcessingError::Decode(
            "la imagen no tiene dimensiones válidas".to_string(),
        ));
    }
    if width > MAX_DIMENSION || height > MAX_DIMENSION {
        return Err(ImageProcessingError::DimensionsTooLarge {
            max_dimension: MAX_DIMENSION,
        });
    }
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(ImageProcessingError::TooManyPixels {
            max_pixels: MAX_PIXELS,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, Rgb, RgbImage, Rgba, RgbaImage};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn encode(image: &DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        image
            .write_to(&mut bytes, format)
            .expect("la imagen sintética debe codificarse");
        bytes.into_inner()
    }

    fn synthetic_rgba() -> RgbaImage {
        let mut image = RgbaImage::new(4, 3);
        for pixel in image.pixels_mut() {
            *pixel = Rgba([40, 120, 200, 255]);
        }
        image.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
        image
    }

    fn temp_file_path(file_name: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("simple-stitch-{nanos}-{file_name}"))
    }

    #[test]
    fn decodes_valid_png_with_dimensions_and_alpha() {
        let bytes = encode(
            &DynamicImage::ImageRgba8(synthetic_rgba()),
            ImageFormat::Png,
        );
        let decoded = decode_bytes(&bytes).expect("PNG válido");
        assert_eq!(decoded.format, SupportedFormat::Png);
        assert_eq!((decoded.width, decoded.height), (4, 3));
        assert!(decoded.has_alpha_channel);
        assert!(decoded.has_transparent_pixels);
        assert_eq!(decoded.pixels.get_pixel(0, 0)[3], 0);
        assert_eq!(decoded.pixels.get_pixel(1, 0)[3], 255);
    }

    #[test]
    fn decodes_valid_jpeg_as_opaque_rgba() {
        let rgb = RgbImage::from_pixel(8, 6, Rgb([200, 30, 40]));
        let bytes = encode(&DynamicImage::ImageRgb8(rgb), ImageFormat::Jpeg);
        let decoded = decode_bytes(&bytes).expect("JPEG válido");
        assert_eq!(decoded.format, SupportedFormat::Jpeg);
        assert_eq!((decoded.width, decoded.height), (8, 6));
        assert!(!decoded.has_alpha_channel);
        assert!(!decoded.has_transparent_pixels);
    }

    #[test]
    fn decodes_valid_webp_with_alpha() {
        let bytes = encode(
            &DynamicImage::ImageRgba8(synthetic_rgba()),
            ImageFormat::WebP,
        );
        let decoded = decode_bytes(&bytes).expect("WebP válido");
        assert_eq!(decoded.format, SupportedFormat::WebP);
        assert_eq!((decoded.width, decoded.height), (4, 3));
        assert!(decoded.has_alpha_channel);
        assert!(decoded.has_transparent_pixels);
    }

    #[test]
    fn rejects_invalid_bytes() {
        let error = decode_bytes(b"esto no es una imagen").expect_err("debe rechazarse");
        assert!(!error.to_string().is_empty());
        assert!(!error.code().is_empty());
    }

    #[test]
    fn rejects_dimensions_and_pixel_overflow() {
        let error = validate_dimensions(MAX_DIMENSION + 1, 10).expect_err("debe rechazarse");
        assert_eq!(error.code(), "dimensions_too_large");

        let error = validate_dimensions(4096, 4096).expect_err("demasiados píxeles");
        assert_eq!(error.code(), "too_many_pixels");
    }

    #[test]
    fn rejects_extension_mismatch_and_unsupported_extension() {
        let png_bytes = encode(
            &DynamicImage::ImageRgba8(synthetic_rgba()),
            ImageFormat::Png,
        );

        let disguised = temp_file_path("disfrazado.jpg");
        std::fs::write(&disguised, &png_bytes).expect("escribir archivo de prueba");
        let error = load_image_file(&disguised).expect_err("debe rechazarse");
        assert_eq!(error.code(), "extension_mismatch");
        let _ = std::fs::remove_file(&disguised);

        let unsupported = temp_file_path("nota.txt");
        std::fs::write(&unsupported, b"hola").expect("escribir archivo de prueba");
        let error = load_image_file(&unsupported).expect_err("debe rechazarse");
        assert_eq!(error.code(), "unsupported_extension");
        let _ = std::fs::remove_file(&unsupported);
    }

    #[test]
    fn loads_valid_file_from_disk() {
        let png_bytes = encode(
            &DynamicImage::ImageRgba8(synthetic_rgba()),
            ImageFormat::Png,
        );
        let path = temp_file_path("valida.png");
        std::fs::write(&path, &png_bytes).expect("escribir archivo de prueba");
        let loaded = load_image_file(&path).expect("archivo PNG válido");
        assert_eq!(loaded.file_size_bytes, png_bytes.len() as u64);
        assert_eq!(loaded.decoded.width, 4);
        let _ = std::fs::remove_file(&path);
    }
}
