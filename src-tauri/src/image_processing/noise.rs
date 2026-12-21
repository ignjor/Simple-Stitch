use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

/// Nivel de reducción de ruido ofrecido al usuario.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoiseLevel {
    #[default]
    Off,
    Low,
    Medium,
    High,
}

/// Aplica limpieza conservadora de ruido con filtros de mediana 3×3.
///
/// - `Low`: mediana 3×3 selectiva; reemplaza un píxel solo si se aleja del
///   mediano en 32 niveles o más y casi todos sus vecinos (todos menos uno)
///   coinciden con el mediano. Elimina motas aisladas sin redondear esquinas.
/// - `Medium`: igual que `Low` con umbral 16 y hasta dos vecinos discrepantes.
/// - `High`: dos pasadas de mediana 3×3 completa; conserva mejor los bordes
///   que un desenfoque global, aunque suaviza detalles de 1-2 px.
///
/// Nunca modifica el canal alfa ni los píxeles totalmente transparentes. Los
/// vecinos transparentes se excluyen del cálculo para no arrastrar su color.
pub fn reduce_noise(image: &mut RgbaImage, level: NoiseLevel) {
    match level {
        NoiseLevel::Off => {}
        NoiseLevel::Low => *image = median_filter(image, Some((32, 1))),
        NoiseLevel::Medium => *image = median_filter(image, Some((16, 2))),
        NoiseLevel::High => {
            let first_pass = median_filter(image, None);
            *image = median_filter(&first_pass, None);
        }
    }
}

fn median_filter(source: &RgbaImage, outlier_rule: Option<(u8, usize)>) -> RgbaImage {
    let (width, height) = source.dimensions();
    let mut output = RgbaImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let center = *source.get_pixel(x, y);
            if center[3] == 0 {
                output.put_pixel(x, y, center);
                continue;
            }

            let mut samples = [[0u8; 3]; 9];
            let mut count = 0usize;

            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let next_x = x as i32 + dx;
                    let next_y = y as i32 + dy;
                    if next_x < 0 || next_y < 0 || next_x >= width as i32 || next_y >= height as i32
                    {
                        continue;
                    }
                    let neighbor = source.get_pixel(next_x as u32, next_y as u32);
                    if neighbor[3] == 0 {
                        continue;
                    }
                    samples[count] = [neighbor[0], neighbor[1], neighbor[2]];
                    count += 1;
                }
            }

            if count < 3 {
                output.put_pixel(x, y, center);
                continue;
            }

            let mut reds = [0u8; 9];
            let mut greens = [0u8; 9];
            let mut blues = [0u8; 9];
            for index in 0..count {
                reds[index] = samples[index][0];
                greens[index] = samples[index][1];
                blues[index] = samples[index][2];
            }
            reds[..count].sort_unstable();
            greens[..count].sort_unstable();
            blues[..count].sort_unstable();
            let median = [reds[count / 2], greens[count / 2], blues[count / 2]];

            if let Some((threshold, allowed_disagreeing)) = outlier_rule {
                let center_difference =
                    channel_difference([center[0], center[1], center[2]], median);
                if center_difference < threshold {
                    output.put_pixel(x, y, center);
                    continue;
                }

                let agreeing_neighbors = samples[..count]
                    .iter()
                    .filter(|sample| channel_difference(**sample, median) <= threshold)
                    .count();
                let neighbor_total = count - 1;
                let disagreeing_neighbors = neighbor_total.saturating_sub(agreeing_neighbors);
                if disagreeing_neighbors > allowed_disagreeing {
                    output.put_pixel(x, y, center);
                    continue;
                }
            }

            output.put_pixel(x, y, Rgba([median[0], median[1], median[2], center[3]]));
        }
    }

    output
}

fn channel_difference(left: [u8; 3], right: [u8; 3]) -> u8 {
    left[0]
        .abs_diff(right[0])
        .max(left[1].abs_diff(right[1]))
        .max(left[2].abs_diff(right[2]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image_with_noise_pixel_and_block() -> RgbaImage {
        let mut image = RgbaImage::new(11, 11);
        for pixel in image.pixels_mut() {
            *pixel = Rgba([240, 240, 240, 255]);
        }
        for y in 4..8 {
            for x in 4..8 {
                image.put_pixel(x, y, Rgba([20, 20, 20, 255]));
            }
        }
        image.put_pixel(1, 1, Rgba([0, 0, 0, 255]));
        image
    }

    #[test]
    fn off_level_leaves_image_untouched() {
        let image = image_with_noise_pixel_and_block();
        let mut processed = image.clone();
        reduce_noise(&mut processed, NoiseLevel::Off);
        assert_eq!(processed, image);
    }

    #[test]
    fn low_and_medium_remove_isolated_noise_and_keep_block() {
        for level in [NoiseLevel::Low, NoiseLevel::Medium] {
            let mut processed = image_with_noise_pixel_and_block();
            reduce_noise(&mut processed, level);
            assert_eq!(processed.get_pixel(1, 1)[0], 240);
            assert_eq!(processed.get_pixel(5, 5)[0], 20);
            assert_eq!(processed.get_pixel(4, 4)[0], 20);
        }
    }

    #[test]
    fn high_preserves_block_center_and_alpha() {
        let mut image = image_with_noise_pixel_and_block();
        image.put_pixel(0, 0, Rgba([200, 100, 50, 0]));
        let mut processed = image;
        reduce_noise(&mut processed, NoiseLevel::High);
        assert_eq!(processed.get_pixel(5, 5)[0], 20);
        assert_eq!(processed.get_pixel(0, 0), &Rgba([200, 100, 50, 0]));
    }
}
