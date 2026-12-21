use super::*;
use image::{Rgba, RgbaImage};

const BLACK: [u8; 4] = [0, 0, 0, 255];
const RED: [u8; 4] = [255, 0, 0, 255];

fn two_color_image_with_transparency() -> RgbaImage {
    let mut image = RgbaImage::from_pixel(4, 4, Rgba([0, 0, 0, 0]));
    for y in 0..2 {
        for x in 0..4 {
            image.put_pixel(x, y, Rgba(BLACK));
        }
    }
    for y in 2..4 {
        for x in 0..2 {
            image.put_pixel(x, y, Rgba(RED));
        }
    }
    image
}

#[test]
fn assigns_exact_palette_labels_and_excludes_transparency() {
    let image = two_color_image_with_transparency();
    let palette = [BLACK, RED];
    let (map, report) = build_label_map(&image, &palette, 128).expect("mapa válido");

    assert_eq!(map.width, 4);
    assert_eq!(map.height, 4);
    assert_eq!(map.label(0, 0), 0);
    assert_eq!(map.label(0, 2), 1);
    assert_eq!(map.label(3, 3), OUTSIDE);
    assert_eq!(map.pixel_counts, vec![8, 4]);
    assert_eq!(report.transparent_pixels, 4);
    assert_eq!(report.partial_alpha_pixels, 0);
    assert_eq!(
        map.pixel_counts.iter().sum::<u32>() + report.transparent_pixels,
        16
    );
}

#[test]
fn partial_alpha_threshold_only_affects_geometric_inclusion() {
    let mut image = RgbaImage::from_pixel(3, 1, Rgba([0, 0, 0, 0]));
    image.put_pixel(0, 0, Rgba([255, 0, 0, 100]));
    image.put_pixel(1, 0, Rgba([255, 0, 0, 200]));
    image.put_pixel(2, 0, Rgba([255, 0, 0, 255]));

    let palette = [RED];
    let (excluded, report) = build_label_map(&image, &palette, 128).expect("mapa válido");
    assert_eq!(excluded.pixel_counts, vec![2]);
    assert_eq!(excluded.label(0, 0), OUTSIDE);
    assert_eq!(excluded.label(1, 0), 0);
    assert_eq!(excluded.label(2, 0), 0);
    assert_eq!(report.partial_alpha_pixels, 2);
    assert_eq!(report.excluded_partial_alpha_pixels, 1);

    // El umbral nunca crea un color mezclado: los píxeles incluidos conservan
    // el RGB exacto de la paleta.
    let (included, report_low) = build_label_map(&image, &palette, 50).expect("mapa válido");
    assert_eq!(included.pixel_counts, vec![3]);
    assert_eq!(report_low.excluded_partial_alpha_pixels, 0);
    assert_eq!(included.rgb, vec![[255, 0, 0]]);
}

#[test]
fn rejects_visible_colors_outside_the_palette() {
    let mut image = RgbaImage::from_pixel(2, 1, Rgba(BLACK));
    image.put_pixel(1, 0, Rgba([0, 255, 0, 255]));
    let error = build_label_map(&image, &[BLACK], 128).expect_err("debe rechazar color ajeno");
    assert_eq!(error.code(), "unmapped_color");
}

#[test]
fn requires_a_visible_palette_and_visible_pixels() {
    let image = RgbaImage::from_pixel(2, 2, Rgba(BLACK));
    let error = build_label_map(&image, &[], 128).expect_err("sin paleta");
    assert_eq!(error.code(), "color_reduction_required");

    let transparent = RgbaImage::from_pixel(2, 2, Rgba([0, 0, 0, 0]));
    let error = build_label_map(&transparent, &[BLACK], 128).expect_err("sin píxeles");
    assert_eq!(error.code(), "invalid_vector_parameters");
}

#[test]
fn counts_eight_connected_components_per_label() {
    let mut image = RgbaImage::from_pixel(5, 5, Rgba([0, 0, 0, 0]));
    // Dos píxeles unidos en diagonal forman una sola isla con 8-conexión.
    image.put_pixel(0, 0, Rgba(RED));
    image.put_pixel(1, 1, Rgba(RED));
    // Componente separada.
    image.put_pixel(4, 4, Rgba(RED));
    let (map, _) = build_label_map(&image, &[RED], 128).expect("mapa válido");
    assert_eq!(count_connected_components(&map, 0), 2);
}

#[test]
fn counts_enclosed_holes_of_a_label() {
    // Anillo de 5x5 con hueco central de 1 píxel.
    let mut image = RgbaImage::from_pixel(5, 5, Rgba(BLACK));
    image.put_pixel(2, 2, Rgba([0, 0, 0, 0]));
    let (map, _) = build_label_map(&image, &[BLACK], 128).expect("mapa válido");
    assert_eq!(count_connected_components(&map, 0), 1);
    assert_eq!(count_enclosed_holes(&map, 0), 1);

    // Un recorte abierto al borde no es un hueco.
    let mut open = RgbaImage::from_pixel(5, 5, Rgba(BLACK));
    open.put_pixel(2, 0, Rgba([0, 0, 0, 0]));
    let (map_open, _) = build_label_map(&open, &[BLACK], 128).expect("mapa válido");
    assert_eq!(count_enclosed_holes(&map_open, 0), 0);
}
