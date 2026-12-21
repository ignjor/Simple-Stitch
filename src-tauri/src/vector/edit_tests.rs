use super::*;
use crate::vector::document::{DocumentIndex, contour_polyline};
use crate::vector::exact_frontend::{FitModeChoice, VectorizationOptions};
use crate::vector::label_map::LabelMap;
use crate::vector::model::{BoundaryGeometry, NodeType, RasterToDesignTransform, VectorDocument};
use crate::vector::vectorize::{VectorizeInput, vectorize};
use image::{Rgba, RgbaImage};

const RED: [u8; 4] = [220, 30, 30, 255];
const BLUE: [u8; 4] = [30, 60, 220, 255];
const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

fn build_from_image(
    image: &RgbaImage,
    palette: &[[u8; 4]],
    fit_mode: FitModeChoice,
) -> (VectorDocument, LabelMap) {
    let transform = RasterToDesignTransform::new(
        image.width(),
        image.height(),
        image.width() as f64,
        image.height() as f64,
        None,
        None,
        None,
    )
    .expect("transformación válida");
    let options = VectorizationOptions {
        fit_mode,
        simplify_px: if fit_mode == FitModeChoice::Spline {
            1.5
        } else {
            0.0
        },
        ..VectorizationOptions::default()
    };
    let output = vectorize(&VectorizeInput {
        source_id: "edit-test",
        raster_revision: 2,
        image,
        palette,
        transform,
        options,
    })
    .expect("vectorización válida");
    let map = std::sync::Arc::try_unwrap(output.label_map).expect("mapa exclusivo");
    (output.document, map)
}

fn split_document(fit_mode: FitModeChoice) -> (VectorDocument, LabelMap) {
    let mut image = RgbaImage::from_pixel(20, 10, Rgba(TRANSPARENT));
    for y in 0..10 {
        for x in 0..20 {
            image.put_pixel(x, y, Rgba(if x < 10 { RED } else { BLUE }));
        }
    }
    build_from_image(&image, &[RED, BLUE], fit_mode)
}

fn circle_document() -> (VectorDocument, LabelMap) {
    let mut image = RgbaImage::from_pixel(48, 48, Rgba(TRANSPARENT));
    for y in 0..48 {
        for x in 0..48 {
            let dx = x as f64 + 0.5 - 24.0;
            let dy = y as f64 + 0.5 - 24.0;
            if dx * dx + dy * dy <= 16.0 * 16.0 {
                image.put_pixel(x, y, Rgba(RED));
            }
        }
    }
    build_from_image(&image, &[RED], FitModeChoice::Spline)
}

fn two_islands_document() -> (VectorDocument, LabelMap) {
    let mut image = RgbaImage::from_pixel(30, 10, Rgba(TRANSPARENT));
    for y in 1..6 {
        for x in 1..6 {
            image.put_pixel(x, y, Rgba(RED));
        }
    }
    for y in 3..8 {
        for x in 20..25 {
            image.put_pixel(x, y, Rgba(RED));
        }
    }
    build_from_image(&image, &[RED], FitModeChoice::Pixel)
}

#[test]
fn assign_color_moves_component_between_regions_and_undo_redo() {
    let (mut document, map) = split_document(FitModeChoice::Pixel);
    let mut history = VectorHistory::new();
    let original = document.clone();
    assert_eq!(document.regions.len(), 2);

    apply_vec_edit(
        &mut document,
        &mut history,
        &map,
        VectorEditOperation::AssignColor {
            component_id: "comp-0-0".to_string(),
            color_id: "color-1".to_string(),
        },
    )
    .expect("cambio de color válido");

    assert_eq!(document.revision, 1);
    assert!(history.can_undo());
    assert!(!history.can_redo());
    assert_eq!(document.regions.len(), 1, "la región roja queda vacía");
    assert_eq!(document.regions[0].color_id, "color-1");
    assert_eq!(document.regions[0].area_mm2, 200.0);
    assert_eq!(document.components[0].color_id, "color-1");
    assert_eq!(document.components[0].region_id, "region-1");
    assert_eq!(document.stats.color_count, 1);
    assert_eq!(document.palette[0].component_count, 0);
    assert_eq!(document.palette[1].component_count, 2);
    // La geometría no cambia; solo la asignación de color.
    assert_eq!(
        document.components[0].contours,
        original.components[0].contours
    );
    // La comparación raster se actualiza con la nueva asignación.
    let red = document
        .raster_validation
        .colors
        .iter()
        .find(|color| color.color_id == "color-0")
        .expect("color comparado");
    assert_eq!(red.vector_pixels, 0);
    assert!(
        document
            .warnings
            .iter()
            .any(|warning| warning.code == "raster_mismatch")
    );

    assert!(undo_vec_edit(&mut document, &mut history, &map).expect("deshacer válido"));
    assert_eq!(document.components[0].color_id, "color-0");
    assert_eq!(document.components[0].region_id, "region-0");
    assert_eq!(document.regions.len(), 2);
    assert_eq!(document.stats.color_count, 2);
    assert_eq!(document.raster_validation.mismatched_pixels, 0);
    assert!(history.can_redo());
    assert_eq!(document.components, original.components);
    assert_eq!(document.regions, original.regions);
    assert_eq!(document.stats, original.stats);

    assert!(redo_vec_edit(&mut document, &mut history, &map).expect("rehacer válido"));
    assert_eq!(document.components[0].color_id, "color-1");
    assert_eq!(document.regions.len(), 1);
    assert_eq!(document.revision, 3);
}

#[test]
fn delete_component_removes_geometry_and_undo_restores_it() {
    let (mut document, map) = two_islands_document();
    let mut history = VectorHistory::new();
    let original = document.clone();
    let boundaries_before = document.boundaries.len();
    let nodes_before = document.nodes.len();
    assert_eq!(document.components.len(), 2);

    apply_vec_edit(
        &mut document,
        &mut history,
        &map,
        VectorEditOperation::DeleteComponent {
            component_id: "comp-0-1".to_string(),
        },
    )
    .expect("eliminación válida");

    assert_eq!(document.components.len(), 1);
    assert_eq!(document.stats.component_count, 1);
    assert_eq!(document.stats.total_area_mm2, 25.0);
    assert!(document.boundaries.len() < boundaries_before);
    assert!(document.nodes.len() < nodes_before);
    assert_eq!(document.raster_validation.mismatched_pixels, 25);

    assert!(undo_vec_edit(&mut document, &mut history, &map).expect("deshacer válido"));
    assert_eq!(document.components, original.components);
    assert_eq!(document.boundaries.len(), boundaries_before);
    assert_eq!(document.nodes.len(), nodes_before);
    assert_eq!(document.stats.total_area_mm2, 50.0);
    assert_eq!(document.raster_validation.mismatched_pixels, 0);
}

#[test]
fn moving_a_shared_node_updates_both_adjacent_regions() {
    let (mut document, map) = split_document(FitModeChoice::Pixel);
    let mut history = VectorHistory::new();
    let index = DocumentIndex::new(&document);
    let shared = document
        .boundaries
        .iter()
        .find(|boundary| boundary.shared)
        .expect("límite compartido")
        .clone();
    let node_id = shared.start_node_id.clone();
    let node_before = index.node(&node_id).expect("nodo válido").clone();
    let inside = |value: f64, size: f64| {
        if value <= 0.0 {
            0.5_f64.min(size * 0.25)
        } else if value >= size {
            size - 0.5
        } else {
            value + 0.5
        }
    };
    let target = PointMm::new(
        inside(node_before.x_mm, 20.0),
        inside(node_before.y_mm, 10.0),
    );
    let areas_before: Vec<f64> = document
        .components
        .iter()
        .map(|component| component.area_mm2)
        .collect();
    drop(index);

    apply_vec_edit(
        &mut document,
        &mut history,
        &map,
        VectorEditOperation::MoveNode {
            node_id: node_id.clone(),
            x_mm: target.x,
            y_mm: target.y,
        },
    )
    .expect("movimiento válido");

    let moved = document
        .nodes
        .iter()
        .find(|node| node.id == node_id)
        .expect("nodo tras mover");
    assert!((moved.x_mm - target.x).abs() < 1e-9);
    assert!((moved.y_mm - target.y).abs() < 1e-9);

    // Ambos componentes siguen compartiendo el mismo límite y sus polilíneas
    // contienen el nodo movido: no hay separación accidental.
    let index = DocumentIndex::new(&document);
    let boundary = index.boundary(&shared.id).expect("límite vigente");
    assert!(boundary.shared);
    assert_eq!(boundary.uses.len(), 2);
    let mut areas_after = Vec::new();
    for component in &document.components {
        let (polyline, _) =
            contour_polyline(&index, &component.contours[0], 0.05).expect("contorno válido");
        let touches = polyline
            .iter()
            .any(|point| (point.x - target.x).abs() < 1e-9 && (point.y - target.y).abs() < 1e-9);
        assert!(
            touches,
            "el componente {} debe reflejar el nodo movido",
            component.id
        );
        areas_after.push(component.area_mm2);
    }
    drop(index);
    assert_ne!(
        areas_after, areas_before,
        "el área cambia en ambas regiones"
    );

    assert!(undo_vec_edit(&mut document, &mut history, &map).expect("deshacer válido"));
    let restored = document
        .nodes
        .iter()
        .find(|node| node.id == node_id)
        .expect("nodo restaurado");
    assert!((restored.x_mm - node_before.x_mm).abs() < 1e-12);
    assert!((restored.y_mm - node_before.y_mm).abs() < 1e-12);
    assert_eq!(document.raster_validation.mismatched_pixels, 0);
}

fn first_cubic_boundary(document: &VectorDocument) -> (String, PointMm) {
    for boundary in &document.boundaries {
        if let BoundaryGeometry::Cubic { c1, .. } = &boundary.geometry {
            return (boundary.id.clone(), *c1);
        }
    }
    panic!("el documento debe tener curvas Bézier");
}

#[test]
fn moving_a_bezier_control_changes_geometry_and_undo_restores_it() {
    let (mut document, map) = circle_document();
    let mut history = VectorHistory::new();
    let (boundary_id, control) = first_cubic_boundary(&document);
    let before_boundaries = document.boundaries.clone();
    let before_area = document.components[0].area_mm2;
    // Mover el control ligeramente hacia el centro del diseño (48×48 mm),
    // manteniéndolo dentro de los límites.
    let center = PointMm::new(24.0, 24.0);
    let toward_center = PointMm::new(center.x - control.x, center.y - control.y);
    let distance = (toward_center.x * toward_center.x + toward_center.y * toward_center.y).sqrt();
    let step = 0.4 / distance.max(1e-6);
    let target = PointMm::new(
        control.x + toward_center.x * step,
        control.y + toward_center.y * step,
    );

    apply_vec_edit(
        &mut document,
        &mut history,
        &map,
        VectorEditOperation::MoveControl {
            boundary_id: boundary_id.clone(),
            side: ControlSide::Start,
            x_mm: target.x,
            y_mm: target.y,
        },
    )
    .expect("movimiento de control válido");

    let boundary = document
        .boundaries
        .iter()
        .find(|boundary| boundary.id == boundary_id)
        .expect("límite vigente");
    match &boundary.geometry {
        BoundaryGeometry::Cubic { c1, .. } => {
            assert!((c1.x - target.x).abs() < 1e-9);
            assert!((c1.y - target.y).abs() < 1e-9);
        }
        BoundaryGeometry::Line => panic!("el límite debe seguir siendo cúbico"),
    }
    assert_ne!(document.components[0].area_mm2, before_area);

    assert!(undo_vec_edit(&mut document, &mut history, &map).expect("deshacer válido"));
    assert_eq!(document.boundaries, before_boundaries);
    assert!((document.components[0].area_mm2 - before_area).abs() < 1e-9);

    assert!(redo_vec_edit(&mut document, &mut history, &map).expect("rehacer válido"));
    assert_ne!(document.components[0].area_mm2, before_area);
}

#[test]
fn smooth_node_aligns_bezier_handles_and_can_be_made_corner_again() {
    let (mut document, map) = circle_document();
    let mut history = VectorHistory::new();
    let node_id = document
        .nodes
        .iter()
        .find(|node| node.node_type == NodeType::Smooth)
        .expect("nodo suave")
        .id
        .clone();

    // Convertir en esquina: no cambia la geometría, solo el tipo.
    apply_vec_edit(
        &mut document,
        &mut history,
        &map,
        VectorEditOperation::SetNodeType {
            node_id: node_id.clone(),
            node_type: NodeType::Corner,
        },
    )
    .expect("cambio a esquina válido");
    assert_eq!(
        document
            .nodes
            .iter()
            .find(|node| node.id == node_id)
            .expect("nodo")
            .node_type,
        NodeType::Corner
    );

    // Romper la tangencia moviendo un control adyacente.
    let attached: Vec<(String, ControlSide, PointMm)> = document
        .boundaries
        .iter()
        .filter_map(|boundary| match &boundary.geometry {
            BoundaryGeometry::Cubic { c1, c2 } => {
                if boundary.start_node_id == node_id {
                    Some((boundary.id.clone(), ControlSide::Start, *c1))
                } else if boundary.end_node_id == node_id {
                    Some((boundary.id.clone(), ControlSide::End, *c2))
                } else {
                    None
                }
            }
            BoundaryGeometry::Line => None,
        })
        .collect();
    assert!(
        attached.len() >= 2,
        "el nodo debe tener al menos dos manijas"
    );
    let (boundary_id, side, control) = attached[1].clone();
    apply_vec_edit(
        &mut document,
        &mut history,
        &map,
        VectorEditOperation::MoveControl {
            boundary_id,
            side,
            x_mm: control.x + 0.6,
            y_mm: control.y - 0.6,
        },
    )
    .expect("movimiento de control válido");

    apply_vec_edit(
        &mut document,
        &mut history,
        &map,
        VectorEditOperation::SetNodeType {
            node_id: node_id.clone(),
            node_type: NodeType::Smooth,
        },
    )
    .expect("cambio a suave válido");

    let node = document
        .nodes
        .iter()
        .find(|node| node.id == node_id)
        .expect("nodo");
    assert_eq!(node.node_type, NodeType::Smooth);
    let vectors: Vec<(f64, f64)> = attached
        .iter()
        .map(|(boundary_id, side, _)| {
            let boundary = document
                .boundaries
                .iter()
                .find(|boundary| &boundary.id == boundary_id)
                .expect("límite");
            let control = match (&boundary.geometry, side) {
                (BoundaryGeometry::Cubic { c1, .. }, ControlSide::Start) => *c1,
                (BoundaryGeometry::Cubic { c2, .. }, ControlSide::End) => *c2,
                _ => panic!("manija cúbica esperada"),
            };
            (control.x - node.x_mm, control.y - node.y_mm)
        })
        .collect();
    let first = vectors[0];
    for other in vectors.iter().skip(1) {
        let length_a = (first.0 * first.0 + first.1 * first.1).sqrt();
        let length_b = (other.0 * other.0 + other.1 * other.1).sqrt();
        let dot = (first.0 * other.0 + first.1 * other.1) / (length_a * length_b);
        assert!(
            dot <= -0.999,
            "las manijas deben quedar alineadas en sentidos opuestos: {dot}"
        );
    }

    // Dos deshaceres vuelven al estado de esquina y al control original.
    assert!(undo_vec_edit(&mut document, &mut history, &map).expect("deshacer"));
    assert_eq!(
        document
            .nodes
            .iter()
            .find(|node| node.id == node_id)
            .expect("nodo")
            .node_type,
        NodeType::Corner
    );
    assert!(undo_vec_edit(&mut document, &mut history, &map).expect("deshacer"));
}

#[test]
fn invalid_edits_are_rejected_without_touching_document_or_history() {
    let (mut document, map) = split_document(FitModeChoice::Pixel);
    let mut history = VectorHistory::new();
    let snapshot = document.clone();

    let line_boundary = document
        .boundaries
        .iter()
        .find(|boundary| matches!(boundary.geometry, BoundaryGeometry::Line))
        .expect("límite recto")
        .clone();
    let start_node = document
        .nodes
        .iter()
        .find(|node| node.id == line_boundary.start_node_id)
        .expect("nodo inicial")
        .clone();
    let end_node = document
        .nodes
        .iter()
        .find(|node| node.id == line_boundary.end_node_id)
        .expect("nodo final")
        .clone();

    let cases: Vec<VectorEditOperation> = vec![
        VectorEditOperation::MoveNode {
            node_id: start_node.id.clone(),
            x_mm: -1.0,
            y_mm: start_node.y_mm,
        },
        VectorEditOperation::MoveNode {
            node_id: start_node.id.clone(),
            x_mm: f64::NAN,
            y_mm: 1.0,
        },
        VectorEditOperation::MoveNode {
            node_id: start_node.id.clone(),
            x_mm: end_node.x_mm,
            y_mm: end_node.y_mm,
        },
        VectorEditOperation::MoveNode {
            node_id: "node-9999".to_string(),
            x_mm: 1.0,
            y_mm: 1.0,
        },
        VectorEditOperation::MoveControl {
            boundary_id: line_boundary.id.clone(),
            side: ControlSide::Start,
            x_mm: 1.0,
            y_mm: 1.0,
        },
        VectorEditOperation::AssignColor {
            component_id: "comp-0-0".to_string(),
            color_id: "color-99".to_string(),
        },
        VectorEditOperation::AssignColor {
            component_id: "comp-0-0".to_string(),
            color_id: "color-0".to_string(),
        },
        VectorEditOperation::AssignColor {
            component_id: "comp-99-0".to_string(),
            color_id: "color-1".to_string(),
        },
        VectorEditOperation::SetNodeType {
            node_id: start_node.id.clone(),
            node_type: start_node.node_type,
        },
        VectorEditOperation::DeleteComponent {
            component_id: "comp-99-0".to_string(),
        },
    ];

    for operation in cases {
        let error = apply_vec_edit(&mut document, &mut history, &map, operation.clone())
            .expect_err("edición inválida");
        assert_eq!(
            error.code(),
            "invalid_vector_edit",
            "operación: {operation:?}"
        );
        assert!(!history.can_undo());
        assert_eq!(
            document, snapshot,
            "el documento no cambia con ediciones inválidas"
        );
    }
}

#[test]
fn undo_and_redo_without_history_do_nothing() {
    let (mut document, map) = split_document(FitModeChoice::Pixel);
    let mut history = VectorHistory::new();
    let snapshot = document.clone();
    assert!(!undo_vec_edit(&mut document, &mut history, &map).expect("sin deshacer"));
    assert!(!redo_vec_edit(&mut document, &mut history, &map).expect("sin rehacer"));
    assert_eq!(document, snapshot);
}
