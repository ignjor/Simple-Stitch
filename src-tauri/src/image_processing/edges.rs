use image::{Rgba, RgbaImage};

/// Aplica una máscara de enfoque moderada (unsharp mask 3×3).
///
/// `sharpness` va de 0 a 100 y se traduce en una intensidad máxima de 1.0, con
/// una única pasada gaussiana 3×3. El límite evita halos fuertes y
/// sobreenfoque. Solo actúa sobre bordes rasterizados: no vectoriza ni dibuja
/// contornos. El alfa se conserva y los vecinos transparentes se sustituyen
/// por el color del píxel central para no generar halos oscuros.
pub fn sharpen_edges(image: &mut RgbaImage, sharpness: u8) {
    let amount = f32::from(sharpness.min(100)) / 100.0;
    if amount <= 0.0 {
        return;
    }

    let source = image.clone();
    let (width, height) = source.dimensions();

    for y in 0..height {
        for x in 0..width {
            let center = *source.get_pixel(x, y);
            if center[3] == 0 {
                continue;
            }

            let mut channel_sums = [0.0f32; 3];
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let weight = match (dx, dy) {
                        (0, 0) => 4.0,
                        (0, _) | (_, 0) => 2.0,
                        _ => 1.0,
                    };
                    let next_x = x as i32 + dx;
                    let next_y = y as i32 + dy;
                    let neighbor = if next_x < 0
                        || next_y < 0
                        || next_x >= width as i32
                        || next_y >= height as i32
                    {
                        center
                    } else {
                        let candidate = *source.get_pixel(next_x as u32, next_y as u32);
                        if candidate[3] == 0 { center } else { candidate }
                    };
                    for channel in 0..3 {
                        channel_sums[channel] += weight * f32::from(neighbor[channel]);
                    }
                }
            }

            let mut sharpened = [0u8; 3];
            for channel in 0..3 {
                let blurred = channel_sums[channel] / 16.0;
                let original = f32::from(center[channel]);
                let value = original + amount * (original - blurred);
                sharpened[channel] = value.round().clamp(0.0, 255.0) as u8;
            }

            image.put_pixel(
                x,
                y,
                Rgba([sharpened[0], sharpened[1], sharpened[2], center[3]]),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbaImage;

    fn step_edge() -> RgbaImage {
        let mut image = RgbaImage::new(5, 3);
        for y in 0..3 {
            for x in 0..5 {
                let value = if x < 2 { 80 } else { 180 };
                image.put_pixel(x, y, Rgba([value, value, value, 255]));
            }
        }
        image
    }

    #[test]
    fn zero_sharpness_is_identity() {
        let image = step_edge();
        let mut processed = image.clone();
        sharpen_edges(&mut processed, 0);
        assert_eq!(processed, image);
    }

    #[test]
    fn sharpening_increases_edge_contrast_without_touching_alpha() {
        let mut image = step_edge();
        image.put_pixel(4, 0, Rgba([180, 180, 180, 120]));
        let before = image.clone();
        sharpen_edges(&mut image, 60);

        let left = i32::from(image.get_pixel(1, 1)[0]);
        let right = i32::from(image.get_pixel(2, 1)[0]);
        let before_left = i32::from(before.get_pixel(1, 1)[0]);
        let before_right = i32::from(before.get_pixel(2, 1)[0]);
        assert!(before_right - before_left > 0);
        assert!(right - left > before_right - before_left);
        assert_eq!(image.get_pixel(4, 0)[3], 120);
    }

    #[test]
    fn transparent_neighbors_do_not_darken_opaque_pixels() {
        let mut image = RgbaImage::new(3, 3);
        for pixel in image.pixels_mut() {
            *pixel = Rgba([0, 0, 0, 0]);
        }
        image.put_pixel(1, 1, Rgba([255, 255, 255, 255]));
        sharpen_edges(&mut image, 100);
        assert_eq!(image.get_pixel(1, 1)[0], 255);
    }
}
