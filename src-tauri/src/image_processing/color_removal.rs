//! Eliminación selectiva de un color de la paleta dentro de un polígono.
//!
//! Esta operación actúa sobre el resultado ya cuantizado, no sobre la máscara
//! previa a la cuantización. Cada operación se guarda de forma semántica y
//! compacta: el polígono normalizado del lazo y la identidad RGBA exacta del
//! color seleccionado. No se guardan copias de la imagen ni se aproxima el
//! color con una tolerancia difusa.
//!
//! El polígono se evalúa con regla par-impar sobre coordenadas de imagen y con
//! los bordes incluidos: un píxel cuyo centro cae exactamente sobre un lado
//! del polígono se considera dentro. El recorrido se limita al rectángulo
//! envolvente del polígono.

use image::{Rgba, RgbaImage};

use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::mask::validate_normalized_point;

/// Operación semántica de eliminación local de un color de la paleta.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorDeletionOperation {
    /// Polígono del lazo en coordenadas normalizadas 0..=1.
    pub polygon: Vec<(f32, f32)>,
    /// Identidad RGBA exacta del color de la paleta seleccionado.
    pub color: [u8; 4],
}

/// Valida un polígono de lazo y el color seleccionado.
pub fn validate_color_deletion(
    polygon: &[(f32, f32)],
    color: [u8; 4],
) -> Result<(), ImageProcessingError> {
    if polygon.len() < 3 {
        return Err(ImageProcessingError::InvalidEdit(
            "el lazo debe contener al menos tres puntos".to_string(),
        ));
    }
    for &(x, y) in polygon {
        validate_normalized_point(x, y)?;
    }
    if color[3] == 0 {
        return Err(ImageProcessingError::InvalidEdit(
            "el color seleccionado no es visible en la paleta".to_string(),
        ));
    }
    Ok(())
}

/// Elimina los píxeles que coinciden exactamente con el color indicado dentro
/// del polígono. Devuelve cuántos píxeles pasaron a transparente.
pub fn apply_color_deletion(
    image: &mut RgbaImage,
    operation: &ColorDeletionOperation,
) -> Result<u32, ImageProcessingError> {
    validate_color_deletion(&operation.polygon, operation.color)?;
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Ok(0);
    }
    let polygon = to_pixel_polygon(&operation.polygon, width, height);
    let Some((start_x, end_x, start_y, end_y)) = polygon_pixel_bounds(&polygon, width, height)
    else {
        return Ok(0);
    };

    let mut removed = 0;
    for y in start_y..=end_y {
        for x in start_x..=end_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            if !point_in_polygon(&polygon, px, py) {
                continue;
            }
            let pixel = image.get_pixel_mut(x, y);
            if pixel[3] == 0 {
                continue;
            }
            if [pixel[0], pixel[1], pixel[2], pixel[3]] == operation.color {
                *pixel = Rgba([0, 0, 0, 0]);
                removed += 1;
            }
        }
    }
    Ok(removed)
}

/// Aplica varias eliminaciones en orden cronológico. Cada una solo afecta a
/// píxeles visibles que coincidan exactamente con su color dentro de su lazo.
pub fn apply_color_deletions(
    image: &mut RgbaImage,
    operations: &[ColorDeletionOperation],
) -> Result<u32, ImageProcessingError> {
    let mut total = 0;
    for operation in operations {
        total += apply_color_deletion(image, operation)?;
    }
    Ok(total)
}

/// Cuenta cuántos píxeles eliminaría una operación nueva sobre la imagen
/// cuantizada base teniendo en cuenta las eliminaciones ya activas, sin
/// modificar la imagen ni clonar el buffer completo.
pub fn count_new_color_matches(
    image: &RgbaImage,
    existing_operations: &[ColorDeletionOperation],
    new_operation: &ColorDeletionOperation,
) -> Result<u32, ImageProcessingError> {
    validate_color_deletion(&new_operation.polygon, new_operation.color)?;
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Ok(0);
    }
    let polygon = to_pixel_polygon(&new_operation.polygon, width, height);
    let Some((start_x, end_x, start_y, end_y)) = polygon_pixel_bounds(&polygon, width, height)
    else {
        return Ok(0);
    };
    let blockers: Vec<Vec<(f32, f32)>> = existing_operations
        .iter()
        .filter(|operation| operation.color == new_operation.color)
        .filter(|operation| operation.polygon.len() >= 3)
        .map(|operation| to_pixel_polygon(&operation.polygon, width, height))
        .collect();

    let mut matched = 0;
    for y in start_y..=end_y {
        for x in start_x..=end_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            if !point_in_polygon(&polygon, px, py) {
                continue;
            }
            let pixel = image.get_pixel(x, y);
            if pixel[3] == 0 {
                continue;
            }
            if [pixel[0], pixel[1], pixel[2], pixel[3]] != new_operation.color {
                continue;
            }
            if blockers
                .iter()
                .any(|blocker| point_in_polygon(blocker, px, py))
            {
                continue;
            }
            matched += 1;
        }
    }
    Ok(matched)
}

fn to_pixel_polygon(polygon: &[(f32, f32)], width: u32, height: u32) -> Vec<(f32, f32)> {
    polygon
        .iter()
        .map(|&(x, y)| (x * width as f32, y * height as f32))
        .collect()
}

/// Rectángulo envolvente en índices de píxel cuyos centros pueden quedar
/// dentro del polígono. Se calcula de forma conservadora para no perder
/// píxeles en los bordes.
fn polygon_pixel_bounds(
    polygon: &[(f32, f32)],
    width: u32,
    height: u32,
) -> Option<(u32, u32, u32, u32)> {
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for &(x, y) in polygon {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    if !min_x.is_finite() || !min_y.is_finite() || !max_x.is_finite() || !max_y.is_finite() {
        return None;
    }
    // Un centro de píxel (x + 0.5) puede estar dentro si queda entre min y max.
    let start_x = ((min_x - 0.5).ceil() as i32).clamp(0, width as i32 - 1) as u32;
    let end_x = ((max_x - 0.5).floor() as i32).clamp(0, width as i32 - 1) as u32;
    let start_y = ((min_y - 0.5).ceil() as i32).clamp(0, height as i32 - 1) as u32;
    let end_y = ((max_y - 0.5).floor() as i32).clamp(0, height as i32 - 1) as u32;
    if start_x > end_x || start_y > end_y {
        return None;
    }
    Some((start_x, end_x, start_y, end_y))
}

/// Comprueba si un punto está dentro del polígono (regla par-impar). Los
/// puntos sobre un lado o vértice se consideran dentro.
pub fn point_in_polygon(polygon: &[(f32, f32)], px: f32, py: f32) -> bool {
    if polygon.len() < 3 {
        return false;
    }
    for index in 0..polygon.len() {
        let (ax, ay) = polygon[index];
        let (bx, by) = polygon[(index + 1) % polygon.len()];
        if point_on_segment(px, py, ax, ay, bx, by) {
            return true;
        }
    }

    let mut inside = false;
    let mut previous = polygon.len() - 1;
    for current in 0..polygon.len() {
        let (xi, yi) = polygon[current];
        let (xj, yj) = polygon[previous];
        let crosses = (yi > py) != (yj > py);
        if crosses {
            let intersection_x = (xj - xi) * (py - yi) / (yj - yi) + xi;
            if px < intersection_x {
                inside = !inside;
            }
        }
        previous = current;
    }
    inside
}

fn point_on_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
    const EPSILON: f32 = 1e-4;
    let cross = (px - ax) * (by - ay) - (py - ay) * (bx - ax);
    if cross.abs() > EPSILON {
        return false;
    }
    let min_x = ax.min(bx) - EPSILON;
    let max_x = ax.max(bx) + EPSILON;
    let min_y = ay.min(by) - EPSILON;
    let max_y = ay.max(by) + EPSILON;
    px >= min_x && px <= max_x && py >= min_y && py <= max_y
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    const BLACK: [u8; 4] = [20, 20, 20, 255];
    const RED: [u8; 4] = [200, 40, 40, 255];
    const GRAY: [u8; 4] = [150, 150, 150, 255];
    const NEAR_GRAY: [u8; 4] = [152, 152, 152, 255];

    fn rect_polygon(
        min_x: f32,
        min_y: f32,
        max_x: f32,
        max_y: f32,
        width: u32,
        height: u32,
    ) -> Vec<(f32, f32)> {
        polygon_from_pixels(
            &[
                (min_x, min_y),
                (max_x, min_y),
                (max_x, max_y),
                (min_x, max_y),
            ],
            width,
            height,
        )
    }

    fn polygon_from_pixels(points: &[(f32, f32)], width: u32, height: u32) -> Vec<(f32, f32)> {
        points
            .iter()
            .map(|&(x, y)| (x / width as f32, y / height as f32))
            .collect()
    }

    fn op(polygon: Vec<(f32, f32)>, color: [u8; 4]) -> ColorDeletionOperation {
        ColorDeletionOperation { polygon, color }
    }

    #[test]
    fn removes_color_only_inside_polygon() {
        let mut image = RgbaImage::from_pixel(10, 6, Rgba([0, 0, 0, 0]));
        for y in 1..4 {
            for x in 1..5 {
                image.put_pixel(x, y, Rgba(GRAY));
            }
        }
        for y in 4..6 {
            for x in 7..10 {
                image.put_pixel(x, y, Rgba(GRAY));
            }
        }
        let polygon = rect_polygon(0.0, 0.0, 5.0, 4.0, 10, 6);
        let removed = apply_color_deletion(&mut image, &op(polygon, GRAY)).expect("válida");
        assert_eq!(removed, 12);
        assert_eq!(image.get_pixel(1, 1)[3], 0);
        assert_eq!(image.get_pixel(4, 3)[3], 0);
        assert_eq!(*image.get_pixel(7, 4), Rgba(GRAY));
        assert_eq!(*image.get_pixel(9, 5), Rgba(GRAY));
    }

    #[test]
    fn only_selected_color_is_removed_inside_polygon() {
        let mut image = RgbaImage::from_pixel(6, 6, Rgba([0, 0, 0, 0]));
        for y in 1..5 {
            for x in 1..5 {
                let color = if x < 3 { GRAY } else { RED };
                image.put_pixel(x, y, Rgba(color));
            }
        }
        let polygon = rect_polygon(0.0, 0.0, 6.0, 6.0, 6, 6);
        let removed = apply_color_deletion(&mut image, &op(polygon, GRAY)).expect("válida");
        assert_eq!(removed, 8);
        assert_eq!(image.get_pixel(1, 1)[3], 0);
        assert_eq!(*image.get_pixel(3, 1), Rgba(RED));
        assert_eq!(*image.get_pixel(4, 4), Rgba(RED));
    }

    #[test]
    fn same_color_in_letters_and_drawing_keeps_the_drawing_outside() {
        let mut image = RgbaImage::from_pixel(12, 10, Rgba([0, 0, 0, 0]));
        for y in 1..3 {
            for x in 1..5 {
                image.put_pixel(x, y, Rgba(GRAY));
                image.put_pixel(x + 6, y, Rgba(BLACK));
            }
        }
        for y in 6..9 {
            for x in 1..10 {
                let color = if x % 2 == 0 { GRAY } else { BLACK };
                image.put_pixel(x, y, Rgba(color));
            }
        }
        let polygon = rect_polygon(0.0, 0.0, 12.0, 4.0, 12, 10);
        let removed = apply_color_deletion(&mut image, &op(polygon, GRAY)).expect("válida");
        assert_eq!(removed, 8);
        assert_eq!(image.get_pixel(1, 1)[3], 0);
        assert_eq!(*image.get_pixel(2, 6), Rgba(GRAY));
        assert_eq!(*image.get_pixel(8, 6), Rgba(GRAY));
        assert_eq!(*image.get_pixel(2, 7), Rgba(GRAY));
        assert_eq!(*image.get_pixel(1, 7), Rgba(BLACK));
    }

    #[test]
    fn polygon_around_multiple_letters_removes_their_shared_color() {
        let mut image = RgbaImage::from_pixel(12, 5, Rgba([0, 0, 0, 0]));
        for &(start_x, start_y) in &[(1u32, 1u32), (8, 1)] {
            for y in start_y..start_y + 3 {
                for x in start_x..start_x + 2 {
                    image.put_pixel(x, y, Rgba(GRAY));
                }
            }
        }
        let polygon = rect_polygon(0.0, 0.0, 12.0, 5.0, 12, 5);
        let removed = apply_color_deletion(&mut image, &op(polygon, GRAY)).expect("válida");
        assert_eq!(removed, 12);
        for &(start_x, start_y) in &[(1u32, 1u32), (8, 1)] {
            for y in start_y..start_y + 3 {
                for x in start_x..start_x + 2 {
                    assert_eq!(image.get_pixel(x, y)[3], 0);
                }
            }
        }
    }

    #[test]
    fn supports_rectangular_triangular_and_irregular_polygons() {
        let base = RgbaImage::from_pixel(8, 8, Rgba(GRAY));

        let mut rect_image = base.clone();
        let rect = polygon_from_pixels(&[(1.0, 1.0), (5.0, 1.0), (5.0, 5.0), (1.0, 5.0)], 8, 8);
        assert_eq!(
            apply_color_deletion(&mut rect_image, &op(rect, GRAY)).unwrap(),
            16
        );
        assert_eq!(rect_image.get_pixel(1, 1)[3], 0);
        assert_eq!(rect_image.get_pixel(4, 4)[3], 0);
        assert_eq!(rect_image.get_pixel(5, 5)[3], 255);

        let mut triangle_image = base.clone();
        let triangle = polygon_from_pixels(&[(0.0, 7.0), (7.0, 7.0), (4.0, 1.0)], 8, 8);
        let triangle_removed =
            apply_color_deletion(&mut triangle_image, &op(triangle, GRAY)).unwrap();
        assert!(triangle_removed > 0);
        assert_eq!(triangle_image.get_pixel(3, 6)[3], 0);
        assert_eq!(triangle_image.get_pixel(0, 0)[3], 255);

        let mut irregular_image = base.clone();
        // Forma cóncava en L alrededor de la zona superior izquierda.
        let irregular = polygon_from_pixels(
            &[
                (1.0, 1.0),
                (6.0, 1.0),
                (6.0, 3.0),
                (3.0, 3.0),
                (3.0, 6.0),
                (1.0, 6.0),
            ],
            8,
            8,
        );
        let irregular_removed =
            apply_color_deletion(&mut irregular_image, &op(irregular, GRAY)).unwrap();
        assert_eq!(irregular_removed, 16);
        assert_eq!(irregular_image.get_pixel(1, 1)[3], 0);
        assert_eq!(irregular_image.get_pixel(5, 2)[3], 0);
        assert_eq!(irregular_image.get_pixel(5, 5)[3], 255);
        assert_eq!(irregular_image.get_pixel(2, 5)[3], 0);
    }

    #[test]
    fn polygon_boundary_includes_pixel_centers_on_edges_deterministically() {
        let mut image = RgbaImage::from_pixel(8, 8, Rgba(GRAY));
        // Lados exactamente sobre centros de píxel: (2.5, 1.5) .. (5.5, 4.5).
        let polygon = polygon_from_pixels(&[(2.5, 1.5), (5.5, 1.5), (5.5, 4.5), (2.5, 4.5)], 8, 8);
        let removed = apply_color_deletion(&mut image, &op(polygon, GRAY)).unwrap();
        assert_eq!(removed, 16);
        assert_eq!(image.get_pixel(2, 1)[3], 0);
        assert_eq!(image.get_pixel(5, 4)[3], 0);
        assert_eq!(image.get_pixel(1, 1)[3], 255);
        assert_eq!(image.get_pixel(6, 4)[3], 255);
    }

    #[test]
    fn transparent_and_differently_transparent_pixels_are_untouched() {
        let mut image = RgbaImage::from_pixel(5, 5, Rgba(GRAY));
        image.put_pixel(1, 1, Rgba([0, 0, 0, 0]));
        image.put_pixel(2, 2, Rgba([150, 150, 150, 128]));
        image.put_pixel(3, 3, Rgba(NEAR_GRAY));
        let before = image.clone();
        let polygon = rect_polygon(0.0, 0.0, 5.0, 5.0, 5, 5);
        let removed = apply_color_deletion(&mut image, &op(polygon, GRAY)).unwrap();
        assert_eq!(removed, 22);
        assert_eq!(*image.get_pixel(1, 1), *before.get_pixel(1, 1));
        assert_eq!(*image.get_pixel(2, 2), *before.get_pixel(2, 2));
        assert_eq!(*image.get_pixel(3, 3), *before.get_pixel(3, 3));
        assert_eq!(image.get_pixel(0, 0)[3], 0);
    }

    #[test]
    fn exact_color_identity_never_removes_a_similar_color() {
        let mut image = RgbaImage::from_pixel(4, 4, Rgba(NEAR_GRAY));
        for x in 0..2 {
            image.put_pixel(x, 0, Rgba(GRAY));
        }
        let polygon = rect_polygon(0.0, 0.0, 4.0, 4.0, 4, 4);
        let removed = apply_color_deletion(&mut image, &op(polygon, GRAY)).unwrap();
        assert_eq!(removed, 2);
        assert_eq!(image.get_pixel(0, 0)[3], 0);
        assert_eq!(image.get_pixel(1, 0)[3], 0);
        assert_eq!(*image.get_pixel(2, 0), Rgba(NEAR_GRAY));
        assert_eq!(*image.get_pixel(3, 3), Rgba(NEAR_GRAY));
    }

    #[test]
    fn operation_without_matches_modifies_nothing() {
        let image = RgbaImage::from_pixel(5, 5, Rgba(RED));
        let before = image.clone();
        let mut working = image;
        let polygon = rect_polygon(0.0, 0.0, 5.0, 5.0, 5, 5);
        assert_eq!(
            apply_color_deletion(&mut working, &op(polygon, GRAY)).unwrap(),
            0
        );
        assert_eq!(working, before);
    }

    #[test]
    fn multiple_deletions_apply_in_order_and_same_selection_removes_other_colors() {
        let mut image = RgbaImage::from_pixel(6, 4, Rgba([0, 0, 0, 0]));
        for x in 0..6 {
            image.put_pixel(x, 0, Rgba(GRAY));
            image.put_pixel(x, 1, Rgba(RED));
            image.put_pixel(x, 2, Rgba(BLACK));
        }
        let polygon = rect_polygon(0.0, 0.0, 3.0, 3.0, 6, 4);
        let operations = vec![op(polygon.clone(), GRAY), op(polygon, RED)];
        let removed = apply_color_deletions(&mut image, &operations).unwrap();
        assert_eq!(removed, 6);
        for x in 0..3 {
            assert_eq!(image.get_pixel(x, 0)[3], 0);
            assert_eq!(image.get_pixel(x, 1)[3], 0);
            assert_eq!(*image.get_pixel(x, 2), Rgba(BLACK));
        }
        for x in 3..6 {
            assert_eq!(*image.get_pixel(x, 0), Rgba(GRAY));
            assert_eq!(*image.get_pixel(x, 1), Rgba(RED));
        }
    }

    #[test]
    fn counting_matches_accounts_for_existing_deletions_without_mutating_base() {
        let mut image = RgbaImage::from_pixel(6, 2, Rgba(GRAY));
        let base_snapshot = image.clone();
        let existing = vec![op(rect_polygon(0.0, 0.0, 3.0, 2.0, 6, 2), GRAY)];
        let new_op = op(rect_polygon(0.0, 0.0, 6.0, 2.0, 6, 2), GRAY);

        let matched = count_new_color_matches(&image, &existing, &new_op).unwrap();
        assert_eq!(matched, 6);
        assert_eq!(image, base_snapshot);

        apply_color_deletion(&mut image, &existing[0]).unwrap();
        assert_eq!(count_new_color_matches(&image, &[], &new_op).unwrap(), 6);
    }

    #[test]
    fn validation_rejects_invalid_polygons_and_invisible_colors() {
        let mut image = RgbaImage::from_pixel(4, 4, Rgba(GRAY));
        assert!(apply_color_deletion(&mut image, &op(vec![(0.0, 0.0), (1.0, 1.0)], GRAY)).is_err());
        assert!(
            apply_color_deletion(
                &mut image,
                &op(vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)], [0, 0, 0, 0])
            )
            .is_err()
        );
        assert!(point_in_polygon(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            0.25,
            0.25
        ));
        assert!(!point_in_polygon(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            0.25,
            0.75
        ));
    }
}
