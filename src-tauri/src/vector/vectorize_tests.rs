use super::*;
use crate::vector::exact_frontend::FitModeChoice;
use crate::vector::model::BoundaryGeometry;
use image::{Rgba, RgbaImage};

const BLACK: [u8; 4] = [18, 18, 18, 255];
const RED: [u8; 4] = [220, 30, 30, 255];
const BLUE: [u8; 4] = [30, 60, 220, 255];
const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

fn canvas(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_pixel(width, height, Rgba(TRANSPARENT))
}

fn fill_rect(image: &mut RgbaImage, x0: u32, y0: u32, x1: u32, y1: u32, color: [u8; 4]) {
    for y in y0..y1 {
        for x in x0..x1 {
            if x < image.width() && y < image.height() {
                image.put_pixel(x, y, Rgba(color));
            }
        }
    }
}

fn pixel_mode() -> VectorizationOptions {
    VectorizationOptions {
        fit_mode: FitModeChoice::Pixel,
        simplify_px: 0.0,
        ..VectorizationOptions::default()
    }
}

fn spline_mode() -> VectorizationOptions {
    VectorizationOptions::default()
}

fn vectorize_fixture(
    image: &RgbaImage,
    palette: &[[u8; 4]],
    options: VectorizationOptions,
    design_width_mm: f64,
    design_height_mm: f64,
) -> VectorizedOutput {
    let transform = RasterToDesignTransform::new(
        image.width(),
        image.height(),
        design_width_mm,
        design_height_mm,
        Some("hoop-100x100".to_string()),
        Some(100.0),
        Some(100.0),
    )
    .expect("transformación válida");
    vectorize(&VectorizeInput {
        source_id: "test-source",
        raster_revision: 7,
        image,
        palette,
        transform,
        options,
    })
    .expect("vectorización válida")
}

fn vectorize_pixel_fixture(image: &RgbaImage, palette: &[[u8; 4]]) -> VectorizedOutput {
    vectorize_fixture(
        image,
        palette,
        pixel_mode(),
        image.width() as f64,
        image.height() as f64,
    )
}

fn color_comparison<'a>(
    output: &'a VectorizedOutput,
    color_id: &str,
) -> &'a crate::vector::model::ColorComparison {
    output
        .document
        .raster_validation
        .colors
        .iter()
        .find(|color| color.color_id == color_id)
        .expect("color comparado")
}

#[test]
fn pixel_mode_is_an_exact_roundtrip_with_interior_hole() {
    // Letra O: anillo negro con hueco transparente interior.
    let mut image = canvas(40, 40);
    fill_rect(&mut image, 4, 4, 36, 36, BLACK);
    fill_rect(&mut image, 14, 14, 26, 26, TRANSPARENT);

    let first = vectorize_pixel_fixture(&image, &[BLACK]);
    let document = &first.document;

    assert_eq!(document.stats.color_count, 1);
    assert_eq!(document.stats.component_count, 1);
    assert_eq!(document.stats.hole_count, 1);
    assert_eq!(document.stats.topological_problem_count, 0);
    assert_eq!(
        document.warnings.len(),
        0,
        "sin avisos: {:?}",
        document.warnings
    );
    assert_eq!(document.raster_validation.mismatched_pixels, 0);
    assert_eq!(document.raster_validation.mismatch_ratio, 0.0);

    let comparison = color_comparison(&first, "color-0");
    assert_eq!(comparison.iou, 1.0);
    assert_eq!(comparison.raster_components, 1);
    assert_eq!(comparison.vector_components, 1);
    assert_eq!(comparison.raster_holes, 1);
    assert_eq!(comparison.vector_holes, 1);

    // Área física real: 32×32 exterior menos 12×12 hueco (1 px = 1 mm).
    let component = &document.components[0];
    assert!(
        (component.area_mm2 - 880.0).abs() < 1e-3,
        "área: {}",
        component.area_mm2
    );
    assert_eq!(component.hole_count, 1);
    assert_eq!(document.palette.len(), 1);
    assert_eq!(
        (
            document.palette[0].r,
            document.palette[0].g,
            document.palette[0].b
        ),
        (18, 18, 18)
    );

    // Determinista con los mismos datos y configuración.
    let second = vectorize_pixel_fixture(&image, &[BLACK]);
    assert_eq!(document, &second.document);
}

#[test]
fn spline_mode_keeps_holes_and_exact_colors() {
    let mut image = canvas(64, 64);
    fill_rect(&mut image, 6, 6, 58, 58, RED);
    fill_rect(&mut image, 24, 24, 40, 40, TRANSPARENT);

    let output = vectorize_fixture(&image, &[RED], spline_mode(), 64.0, 64.0);
    let document = &output.document;

    assert_eq!(document.palette.len(), 1, "no aparecen colores adicionales");
    assert_eq!(document.stats.component_count, 1);
    assert_eq!(document.stats.hole_count, 1);
    assert_eq!(document.settings.fit_mode, "spline");
    assert!(
        document
            .settings
            .vector_base_version
            .contains("vtracer-1.0.0")
    );
    assert_eq!(document.stats.topological_problem_count, 0);

    let comparison = color_comparison(&output, "color-0");
    assert!(comparison.iou > 0.92, "IoU spline: {}", comparison.iou);
    assert_eq!(comparison.raster_components, 1);
    assert_eq!(comparison.vector_components, 1);
    assert_eq!(comparison.raster_holes, 1);
    assert_eq!(comparison.vector_holes, 1);

    // El hueco conserva área aproximada: 52×52 - 16×16 = 2448 mm².
    let area = document.components[0].area_mm2;
    assert!((area - 2448.0).abs() < 2448.0 * 0.05, "área spline: {area}");
}

#[test]
fn spline_circle_uses_curves_and_smooth_nodes() {
    let mut image = canvas(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let dx = x as f64 + 0.5 - 32.0;
            let dy = y as f64 + 0.5 - 32.0;
            if dx * dx + dy * dy <= 24.0 * 24.0 {
                image.put_pixel(x, y, Rgba(BLUE));
            }
        }
    }

    let output = vectorize_fixture(&image, &[BLUE], spline_mode(), 64.0, 64.0);
    let document = &output.document;
    assert_eq!(document.stats.component_count, 1);
    assert!(
        document
            .boundaries
            .iter()
            .any(|boundary| matches!(boundary.geometry, BoundaryGeometry::Cubic { .. })),
        "el círculo debe contener curvas Bézier"
    );
    assert!(
        document
            .nodes
            .iter()
            .any(|node| node.node_type == crate::vector::model::NodeType::Smooth),
        "el círculo debe conservar nodos suaves"
    );
    let comparison = color_comparison(&output, "color-0");
    assert!(comparison.iou > 0.93, "IoU círculo: {}", comparison.iou);
    assert!(document.raster_validation.mismatched_pixels > 0);
    assert!(
        document.raster_validation.mismatch_ratio < 0.06,
        "desviación controlada: {}",
        document.raster_validation.mismatch_ratio
    );
}

#[test]
fn adjacent_colors_share_boundaries_with_opposite_direction() {
    let mut image = canvas(20, 12);
    fill_rect(&mut image, 0, 0, 10, 12, RED);
    fill_rect(&mut image, 10, 0, 20, 12, BLUE);

    let output = vectorize_pixel_fixture(&image, &[RED, BLUE]);
    let document = &output.document;
    assert_eq!(document.stats.component_count, 2);
    assert!(
        document.stats.shared_boundary_count > 0,
        "debe haber límites compartidos"
    );
    let shared: Vec<_> = document
        .boundaries
        .iter()
        .filter(|boundary| boundary.shared)
        .collect();
    for boundary in &shared {
        let components: std::collections::HashSet<&str> = boundary
            .uses
            .iter()
            .map(|usage| usage.component_id.as_str())
            .collect();
        assert_eq!(components.len(), 2, "el límite lo usan dos componentes");
        let forwards: std::collections::HashSet<bool> =
            boundary.uses.iter().map(|usage| usage.forward).collect();
        assert_eq!(
            forwards.len(),
            2,
            "cada región recorre el límite en sentido opuesto"
        );
    }
    assert_eq!(document.raster_validation.mismatched_pixels, 0);
    assert_eq!(color_comparison(&output, "color-0").iou, 1.0);
    assert_eq!(color_comparison(&output, "color-1").iou, 1.0);

    // Cada mitad mide 10 × 12 mm; la suma cubre el diseño completo.
    assert!((document.stats.total_area_mm2 - 240.0).abs() < 1e-6);
}

#[test]
fn adjacent_colors_stay_seam_free_in_spline_mode() {
    let mut image = canvas(48, 24);
    fill_rect(&mut image, 0, 0, 24, 24, RED);
    fill_rect(&mut image, 24, 0, 48, 24, BLUE);

    let output = vectorize_fixture(&image, &[RED, BLUE], spline_mode(), 48.0, 24.0);
    let document = &output.document;
    assert_eq!(document.stats.component_count, 2);
    assert!(document.stats.shared_boundary_count > 0);
    let red = color_comparison(&output, "color-0");
    let blue = color_comparison(&output, "color-1");
    assert!(red.iou > 0.98, "IoU rojo: {}", red.iou);
    assert!(blue.iou > 0.98, "IoU azul: {}", blue.iou);
    assert!(
        document.raster_validation.mismatch_ratio < 0.02,
        "sin separaciones apreciables: {}",
        document.raster_validation.mismatch_ratio
    );
}

#[test]
fn disconnected_islands_of_the_same_color_stay_separate() {
    let mut image = canvas(30, 10);
    fill_rect(&mut image, 1, 1, 6, 6, RED);
    fill_rect(&mut image, 20, 3, 25, 8, RED);

    let output = vectorize_pixel_fixture(&image, &[RED]);
    let document = &output.document;
    assert_eq!(document.stats.color_count, 1);
    assert_eq!(document.stats.region_count, 1);
    assert_eq!(document.stats.component_count, 2);
    assert_eq!(document.palette.len(), 1);
    assert_eq!(document.palette[0].component_count, 2);
    assert_eq!(document.regions[0].component_count, 2);
    assert_eq!(document.components[0].area_mm2, 25.0);
    assert_eq!(document.components[1].area_mm2, 25.0);
    let comparison = color_comparison(&output, "color-0");
    assert_eq!(comparison.raster_components, 2);
    assert_eq!(comparison.vector_components, 2);
    assert_eq!(comparison.iou, 1.0);
    assert_eq!(document.raster_validation.mismatched_pixels, 0);
}

#[test]
fn small_islands_are_warned_but_never_deleted() {
    // Escala 0,5 mm/px: un píxel mide 0,25 mm², por debajo de 0,8 mm².
    let mut image = canvas(20, 20);
    image.put_pixel(2, 2, Rgba(RED));
    fill_rect(&mut image, 10, 10, 16, 16, RED);

    let output = vectorize_fixture(&image, &[RED], pixel_mode(), 10.0, 10.0);
    let document = &output.document;
    assert_eq!(
        document.stats.component_count, 2,
        "la isla diminuta se conserva"
    );
    assert_eq!(document.stats.small_component_count, 1);
    let warning = document
        .warnings
        .iter()
        .find(|warning| warning.code == "small_component")
        .expect("aviso de componente pequeño");
    assert!(warning.component_id.is_some());
    assert_eq!(warning.color_id.as_deref(), Some("color-0"));
    assert!(warning.message.contains("mm²"));
    assert_eq!(document.raster_validation.mismatched_pixels, 0);
}

#[test]
fn letter_b_with_two_holes_preserves_both_holes() {
    let mut image = canvas(50, 60);
    fill_rect(&mut image, 8, 4, 42, 56, BLACK);
    fill_rect(&mut image, 16, 12, 34, 26, TRANSPARENT);
    fill_rect(&mut image, 16, 34, 34, 48, TRANSPARENT);

    let output = vectorize_pixel_fixture(&image, &[BLACK]);
    let document = &output.document;
    assert_eq!(document.stats.component_count, 1);
    assert_eq!(document.stats.hole_count, 2);
    let comparison = color_comparison(&output, "color-0");
    assert_eq!(comparison.raster_holes, 2);
    assert_eq!(comparison.vector_holes, 2);
    assert_eq!(comparison.iou, 1.0);
    assert_eq!(document.raster_validation.mismatched_pixels, 0);
    // 34×52 exterior - 2 × (18×14) huecos.
    let expected = 34.0 * 52.0 - 2.0 * 18.0 * 14.0;
    assert!((document.components[0].area_mm2 - expected).abs() < 1e-6);
}

#[test]
fn sharp_letter_vertices_remain_corners_in_spline_mode() {
    // Forma tipo «A» / «M»: triángulo con dos esquinas agudas en la base.
    let mut image = canvas(40, 44);
    for y in 4..40 {
        let left = 4.0 + (y as f64 - 4.0) * (16.0 / 36.0);
        let right = 36.0 - (y as f64 - 4.0) * (16.0 / 36.0);
        for x in 0..40 {
            let px = x as f64 + 0.5;
            if px >= left && px <= right {
                image.put_pixel(x, y, Rgba(BLACK));
            }
        }
    }

    let output = vectorize_fixture(&image, &[BLACK], spline_mode(), 40.0, 44.0);
    let document = &output.document;
    assert_eq!(document.stats.component_count, 1);
    let corners = document
        .nodes
        .iter()
        .filter(|node| node.node_type == crate::vector::model::NodeType::Corner)
        .count();
    assert!(
        corners >= 2,
        "la forma debe conservar esquinas agudas: {corners}"
    );
    let comparison = color_comparison(&output, "color-0");
    assert!(comparison.iou > 0.90, "IoU triángulo: {}", comparison.iou);
}

#[test]
fn physical_transform_maps_pixels_to_millimeters_inside_the_hoop() {
    let mut image = canvas(40, 20);
    fill_rect(&mut image, 0, 0, 40, 20, BLACK);

    let output = vectorize_fixture(&image, &[BLACK], pixel_mode(), 100.0, 50.0);
    let document = &output.document;
    assert_eq!(document.transform.scale_x_mm_per_px, 2.5);
    assert_eq!(document.transform.scale_y_mm_per_px, 2.5);
    assert_eq!(document.transform.design_offset_mm.x, 0.0);
    assert_eq!(document.transform.design_offset_mm.y, 25.0);
    assert!((document.stats.total_area_mm2 - 5000.0).abs() < 0.01);
    let component = &document.components[0];
    assert!((component.bounds_min_mm.x - 0.0).abs() < 1e-6);
    assert!((component.bounds_min_mm.y - 0.0).abs() < 1e-6);
    assert!((component.bounds_max_mm.x - 100.0).abs() < 1e-6);
    assert!((component.bounds_max_mm.y - 50.0).abs() < 1e-6);
    assert!(document.transform.flatten_tolerance_mm <= 0.05);
}

#[test]
fn transparent_outer_background_never_creates_a_thread_color() {
    let mut image = canvas(24, 24);
    fill_rect(&mut image, 6, 6, 18, 18, RED);
    let output = vectorize_pixel_fixture(&image, &[RED]);
    let document = &output.document;
    assert_eq!(document.palette.len(), 1);
    assert_eq!(document.stats.color_count, 1);
    assert_eq!(document.stats.component_count, 1);
    assert_eq!(document.stats.hole_count, 0);
    assert_eq!(document.components[0].color_id, "color-0");
    assert_eq!(document.stats.transparent_pixels, 24 * 24 - 12 * 12);
    assert_eq!(document.raster_validation.mismatched_pixels, 0);
}

#[test]
fn partial_alpha_warns_and_threshold_changes_geometric_inclusion() {
    let mut image = canvas(10, 10);
    fill_rect(&mut image, 1, 1, 9, 9, RED);
    for y in 1..9 {
        image.put_pixel(1, y, Rgba([220, 30, 30, 120]));
    }

    let excluded = vectorize_fixture(&image, &[RED], options_with_threshold(128), 10.0, 10.0);
    let excluded_doc = &excluded.document;
    assert_eq!(excluded_doc.stats.partial_alpha_pixels, 8);
    assert_eq!(excluded_doc.stats.excluded_partial_alpha_pixels, 8);
    assert!(
        excluded_doc
            .warnings
            .iter()
            .any(|warning| warning.code == "partial_alpha")
    );
    // El color sigue siendo el RGB exacto de la paleta (sin colores mezclados).
    assert_eq!(excluded_doc.palette.len(), 1);
    assert_eq!(
        (
            excluded_doc.palette[0].r,
            excluded_doc.palette[0].g,
            excluded_doc.palette[0].b
        ),
        (220, 30, 30)
    );
    let excluded_comparison = color_comparison(&excluded, "color-0");
    assert_eq!(excluded_comparison.raster_pixels, 56);

    let included = vectorize_fixture(&image, &[RED], options_with_threshold(64), 10.0, 10.0);
    let included_doc = &included.document;
    assert_eq!(included_doc.stats.excluded_partial_alpha_pixels, 0);
    assert_eq!(included_doc.stats.partial_alpha_pixels, 8);
    let included_comparison = color_comparison(&included, "color-0");
    assert_eq!(included_comparison.raster_pixels, 64);
}

fn options_with_threshold(alpha_threshold: u8) -> VectorizationOptions {
    VectorizationOptions {
        alpha_threshold,
        ..VectorizationOptions::default()
    }
}

#[test]
fn options_are_validated_before_vectorizing() {
    let image = canvas(4, 4);
    let transform = RasterToDesignTransform::new(4, 4, 10.0, 10.0, None, None, None)
        .expect("transformación válida");
    let invalid = VectorizationOptions {
        alpha_threshold: 0,
        ..VectorizationOptions::default()
    };
    let error = vectorize(&VectorizeInput {
        source_id: "test",
        raster_revision: 1,
        image: &image,
        palette: &[RED],
        transform,
        options: invalid,
    })
    .expect_err("umbral inválido");
    assert_eq!(error.code(), "invalid_vector_parameters");

    let wrong_transform =
        RasterToDesignTransform::new(8, 8, 10.0, 10.0, None, None, None).expect("válida");
    let error = vectorize(&VectorizeInput {
        source_id: "test",
        raster_revision: 1,
        image: &image,
        palette: &[RED],
        transform: wrong_transform,
        options: VectorizationOptions::default(),
    })
    .expect_err("dimensiones incoherentes");
    assert_eq!(error.code(), "invalid_vector_parameters");
}
