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
    ColorDeletionOperation {
        polygon,
        colors: vec![color],
    }
}

fn op_many(polygon: Vec<(f32, f32)>, colors: &[[u8; 4]]) -> ColorDeletionOperation {
    ColorDeletionOperation {
        polygon,
        colors: colors.to_vec(),
    }
}

fn merge(polygon: Vec<(f32, f32)>, source: [u8; 4], target: [u8; 4]) -> ColorMergeOperation {
    ColorMergeOperation {
        polygon,
        source,
        target,
    }
}

fn palette_with(colors: &[[u8; 4]]) -> Vec<[u8; 4]> {
    colors.to_vec()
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
    let triangle_removed = apply_color_deletion(&mut triangle_image, &op(triangle, GRAY)).unwrap();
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
    let palette = palette_with(&[GRAY, RED, BLACK]);
    let operations = vec![
        ColorOperation::Deletion(op(polygon.clone(), GRAY)),
        ColorOperation::Deletion(op(polygon, RED)),
    ];
    let removed = apply_color_operations(&mut image, &palette, &operations).unwrap();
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
    let palette = palette_with(&[GRAY]);
    let existing = vec![ColorOperation::Deletion(op(
        rect_polygon(0.0, 0.0, 3.0, 2.0, 6, 2),
        GRAY,
    ))];
    let new_op = ColorOperation::Deletion(op(rect_polygon(0.0, 0.0, 6.0, 2.0, 6, 2), GRAY));

    let matched = count_new_color_operation(&image, &palette, &existing, &new_op).unwrap();
    assert_eq!(matched, 6);
    assert_eq!(image, base_snapshot);

    apply_color_deletion(
        &mut image,
        &op(rect_polygon(0.0, 0.0, 3.0, 2.0, 6, 2), GRAY),
    )
    .unwrap();
    assert_eq!(
        count_new_color_operation(&image, &palette, &[], &new_op).unwrap(),
        6
    );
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

#[test]
fn multiple_colors_are_removed_in_a_single_operation_only_inside_polygon() {
    let mut image = RgbaImage::from_pixel(10, 6, Rgba([0, 0, 0, 0]));
    for y in 0..4 {
        for x in 0..5 {
            let color = match x % 3 {
                0 => GRAY,
                1 => RED,
                _ => BLACK,
            };
            image.put_pixel(x, y, Rgba(color));
        }
        for x in 5..10 {
            let color = if x % 2 == 0 { GRAY } else { RED };
            image.put_pixel(x, y, Rgba(color));
        }
    }
    let polygon = rect_polygon(0.0, 0.0, 5.0, 4.0, 10, 6);
    let removed =
        apply_color_deletion(&mut image, &op_many(polygon, &[GRAY, RED])).expect("válida");
    assert_eq!(removed, 16);
    for y in 0..4 {
        for x in 0..5 {
            if x % 3 == 2 {
                assert_eq!(*image.get_pixel(x, y), Rgba(BLACK));
            } else {
                assert_eq!(*image.get_pixel(x, y), Rgba([0, 0, 0, 0]));
            }
        }
        for x in 5..10 {
            let expected = if x % 2 == 0 { GRAY } else { RED };
            assert_eq!(*image.get_pixel(x, y), Rgba(expected));
        }
    }
}

#[test]
fn merge_converts_source_into_exact_target_only_inside_polygon() {
    let mut image = RgbaImage::from_pixel(10, 4, Rgba(GRAY));
    for y in 0..4 {
        for x in 5..10 {
            image.put_pixel(x, y, Rgba(RED));
        }
    }
    image.put_pixel(0, 3, Rgba(BLACK));
    let polygon = rect_polygon(0.0, 0.0, 5.0, 2.0, 10, 4);
    let converted = apply_color_merge(&mut image, &merge(polygon, GRAY, RED)).expect("válida");
    assert_eq!(converted, 10);
    for y in 0..2 {
        for x in 0..5 {
            assert_eq!(*image.get_pixel(x, y), Rgba(RED));
        }
    }
    assert_eq!(*image.get_pixel(0, 2), Rgba(GRAY));
    assert_eq!(*image.get_pixel(4, 3), Rgba(GRAY));
    assert_eq!(*image.get_pixel(0, 3), Rgba(BLACK));
    for y in 0..4 {
        for x in 5..10 {
            assert_eq!(*image.get_pixel(x, y), Rgba(RED));
        }
    }
}

#[test]
fn merge_keeps_other_colors_and_never_averages_inside_polygon() {
    let mut image = RgbaImage::from_pixel(6, 2, Rgba(BLACK));
    for x in 0..2 {
        image.put_pixel(x, 0, Rgba(GRAY));
        image.put_pixel(x, 1, Rgba(RED));
    }
    image.put_pixel(4, 0, Rgba(NEAR_GRAY));
    let polygon = rect_polygon(0.0, 0.0, 6.0, 2.0, 6, 2);
    let converted = apply_color_merge(&mut image, &merge(polygon, GRAY, RED)).unwrap();
    assert_eq!(converted, 2);
    assert_eq!(*image.get_pixel(0, 0), Rgba(RED));
    assert_eq!(*image.get_pixel(1, 0), Rgba(RED));
    assert_eq!(*image.get_pixel(4, 0), Rgba(NEAR_GRAY));
    assert_eq!(*image.get_pixel(0, 1), Rgba(RED));
    assert_eq!(*image.get_pixel(5, 1), Rgba(BLACK));
}

#[test]
fn merge_supports_reverse_direction() {
    let mut image = RgbaImage::from_pixel(4, 2, Rgba(GRAY));
    image.put_pixel(3, 1, Rgba(RED));
    let polygon = rect_polygon(0.0, 0.0, 4.0, 2.0, 4, 2);
    let converted = apply_color_merge(&mut image, &merge(polygon, RED, GRAY)).unwrap();
    assert_eq!(converted, 1);
    assert_eq!(*image.get_pixel(3, 1), Rgba(GRAY));
    for pixel in image.pixels() {
        assert_eq!(*pixel, Rgba(GRAY));
    }
}

#[test]
fn merge_requires_exact_colors_in_the_base_palette() {
    let original = RgbaImage::from_pixel(4, 2, Rgba(GRAY));
    let polygon = rect_polygon(0.0, 0.0, 4.0, 2.0, 4, 2);
    let operation = ColorOperation::Merge(merge(polygon.clone(), GRAY, RED));

    let mut without_target = original.clone();
    assert_eq!(
        apply_color_operations(
            &mut without_target,
            &[GRAY],
            std::slice::from_ref(&operation)
        )
        .unwrap(),
        0
    );
    assert_eq!(without_target, original);

    let mut without_source = original.clone();
    assert_eq!(
        apply_color_operations(
            &mut without_source,
            &[RED],
            std::slice::from_ref(&operation)
        )
        .unwrap(),
        0
    );
    assert_eq!(without_source, original);

    let mut with_both = original.clone();
    assert_eq!(
        apply_color_operations(
            &mut with_both,
            &[GRAY, RED],
            std::slice::from_ref(&operation)
        )
        .unwrap(),
        8
    );
    assert!(with_both.pixels().all(|pixel| *pixel == Rgba(RED)));
}

#[test]
fn merge_validation_rejects_same_colors_invisible_colors_and_invalid_polygons() {
    let polygon = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
    let mut image = RgbaImage::from_pixel(4, 4, Rgba(GRAY));
    assert!(validate_color_merge(&polygon, GRAY, GRAY).is_err());
    assert!(validate_color_merge(&polygon, [0, 0, 0, 0], RED).is_err());
    assert!(validate_color_merge(&polygon, GRAY, [0, 0, 0, 0]).is_err());
    assert!(validate_color_merge(&[(0.0, 0.0), (1.0, 1.0)], GRAY, RED).is_err());
    assert!(
        apply_color_merge(&mut image, &merge(polygon.clone(), GRAY, GRAY)).is_err(),
        "origen y destino iguales deben rechazarse"
    );
    assert!(validate_color_deletion(&polygon, &[]).is_err());
    assert!(validate_color_deletion(&polygon, &[GRAY, [0, 0, 0, 0]]).is_err());
}

#[test]
fn color_operations_apply_chronologically_inside_the_same_polygon() {
    let mut image = RgbaImage::from_pixel(4, 2, Rgba(GRAY));
    for x in 0..4 {
        image.put_pixel(x, 1, Rgba(RED));
    }
    let polygon = rect_polygon(0.0, 0.0, 4.0, 2.0, 4, 2);
    let palette = palette_with(&[GRAY, RED]);

    let mut merge_then_delete = image.clone();
    let operations = vec![
        ColorOperation::Merge(merge(polygon.clone(), GRAY, RED)),
        ColorOperation::Deletion(op(polygon.clone(), RED)),
    ];
    let affected = apply_color_operations(&mut merge_then_delete, &palette, &operations).unwrap();
    assert_eq!(affected, 12);
    assert!(merge_then_delete.pixels().all(|pixel| pixel[3] == 0));

    let mut delete_then_merge = image.clone();
    let operations = vec![
        ColorOperation::Deletion(op(polygon.clone(), RED)),
        ColorOperation::Merge(merge(polygon, GRAY, RED)),
    ];
    let affected = apply_color_operations(&mut delete_then_merge, &palette, &operations).unwrap();
    assert_eq!(affected, 8);
    for x in 0..4 {
        assert_eq!(*delete_then_merge.get_pixel(x, 0), Rgba(RED));
        assert_eq!(delete_then_merge.get_pixel(x, 1)[3], 0);
    }
}

#[test]
fn counting_new_operations_simulates_existing_merges_and_deletions() {
    let mut image = RgbaImage::from_pixel(6, 2, Rgba(GRAY));
    for x in 0..6 {
        image.put_pixel(x, 1, Rgba(BLACK));
    }
    let base_snapshot = image.clone();
    let palette = palette_with(&[GRAY, RED, BLACK]);
    let left = rect_polygon(0.0, 0.0, 3.0, 2.0, 6, 2);
    let whole = rect_polygon(0.0, 0.0, 6.0, 2.0, 6, 2);
    let existing = vec![ColorOperation::Merge(merge(left.clone(), GRAY, RED))];

    let delete_target = ColorOperation::Deletion(op(whole.clone(), RED));
    let matched = count_new_color_operation(&image, &palette, &existing, &delete_target).unwrap();
    assert_eq!(matched, 3);
    assert_eq!(image, base_snapshot);

    let merge_gray = ColorOperation::Merge(merge(whole.clone(), GRAY, BLACK));
    assert_eq!(
        count_new_color_operation(&image, &palette, &existing, &merge_gray).unwrap(),
        3
    );

    let blocked_delete = ColorOperation::Deletion(op(left, GRAY));
    assert_eq!(
        count_new_color_operation(&image, &palette, &existing, &blocked_delete).unwrap(),
        0
    );

    let merge_missing_target = ColorOperation::Merge(merge(whole, GRAY, [1, 2, 3, 255]));
    assert_eq!(
        count_new_color_operation(&image, &palette, &existing, &merge_missing_target).unwrap(),
        0
    );
}
