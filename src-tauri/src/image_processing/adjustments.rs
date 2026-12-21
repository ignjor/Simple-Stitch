use image::RgbaImage;

/// Aplica brillo, contraste y saturación sobre la copia de trabajo.
///
/// Entradas esperadas (validadas por el pipeline):
/// - `brightness`, `contrast` y `saturation` en el rango -100..=100.
///
/// Orden interno: brillo → contraste → saturación. Todos los ajustes se aplican
/// solo a RGB; el canal alfa se conserva intacto y los píxeles totalmente
/// transparentes no se alteran.
pub fn apply_tonal_adjustments(
    image: &mut RgbaImage,
    brightness: i32,
    contrast: i32,
    saturation: i32,
) {
    if brightness == 0 && contrast == 0 && saturation == 0 {
        return;
    }

    let brightness_offset = (brightness as f32 / 100.0) * 255.0;
    let contrast_factor = 1.0 + (contrast as f32 / 100.0);
    let saturation_factor = 1.0 + (saturation as f32 / 100.0);

    for pixel in image.pixels_mut() {
        if pixel[3] == 0 {
            continue;
        }

        let mut red = f32::from(pixel[0]) + brightness_offset;
        let mut green = f32::from(pixel[1]) + brightness_offset;
        let mut blue = f32::from(pixel[2]) + brightness_offset;

        red = (red - 128.0) * contrast_factor + 128.0;
        green = (green - 128.0) * contrast_factor + 128.0;
        blue = (blue - 128.0) * contrast_factor + 128.0;

        let luma = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
        red = luma + (red - luma) * saturation_factor;
        green = luma + (green - luma) * saturation_factor;
        blue = luma + (blue - luma) * saturation_factor;

        pixel[0] = clamp_channel(red);
        pixel[1] = clamp_channel(green);
        pixel[2] = clamp_channel(blue);
    }
}

fn clamp_channel(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn single_pixel(color: [u8; 4]) -> RgbaImage {
        let mut image = RgbaImage::new(1, 1);
        image.put_pixel(0, 0, Rgba(color));
        image
    }

    #[test]
    fn neutral_values_do_not_change_pixels() {
        let mut image = single_pixel([90, 140, 200, 210]);
        apply_tonal_adjustments(&mut image, 0, 0, 0);
        assert_eq!(image.get_pixel(0, 0), &Rgba([90, 140, 200, 210]));
    }

    #[test]
    fn brightness_extremes_reach_black_and_white_keeping_alpha() {
        let mut image = single_pixel([100, 120, 140, 180]);
        apply_tonal_adjustments(&mut image, 100, 0, 0);
        assert_eq!(image.get_pixel(0, 0), &Rgba([255, 255, 255, 180]));

        let mut image = single_pixel([100, 120, 140, 180]);
        apply_tonal_adjustments(&mut image, -100, 0, 0);
        assert_eq!(image.get_pixel(0, 0), &Rgba([0, 0, 0, 180]));
    }

    #[test]
    fn contrast_expands_and_flattens_tones() {
        let mut image = single_pixel([100, 100, 100, 255]);
        apply_tonal_adjustments(&mut image, 0, 100, 0);
        assert_eq!(image.get_pixel(0, 0), &Rgba([72, 72, 72, 255]));

        let mut image = single_pixel([40, 200, 90, 255]);
        apply_tonal_adjustments(&mut image, 0, -100, 0);
        assert_eq!(image.get_pixel(0, 0), &Rgba([128, 128, 128, 255]));
    }

    #[test]
    fn saturation_boost_intensifies_color_without_touching_alpha() {
        let mut image = single_pixel([200, 100, 100, 128]);
        apply_tonal_adjustments(&mut image, 0, 0, 100);
        let pixel = image.get_pixel(0, 0);
        assert_eq!(pixel[3], 128);
        assert_eq!(pixel[0], 255);
        assert!(pixel[1] < 100 && pixel[2] < 100);
    }

    #[test]
    fn fully_transparent_pixels_are_not_modified() {
        let mut image = single_pixel([10, 20, 30, 0]);
        apply_tonal_adjustments(&mut image, 100, 100, 100);
        assert_eq!(image.get_pixel(0, 0), &Rgba([10, 20, 30, 0]));
    }
}
