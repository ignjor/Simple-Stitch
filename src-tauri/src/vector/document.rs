//! Operaciones derivadas sobre el documento vectorial: resolución de
//! contornos a partir de límites compartidos, validación topológica,
//! reconstrucción de regiones, estadísticas y advertencias.
//!
//! Los componentes, límites y nodos son la fuente de verdad editable; las
//! regiones, áreas, límites envolventes, estadísticas y avisos se recalculan
//! siempre a partir de ellos.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use clipper2_rust::core::FillRule;

use crate::vector::error::VectorError;
use crate::vector::geometry::{
    PathSegment, bounds_mm, flatten_segments, point_inside_ring, points_close,
    ring_signed_area_clipper_mm2, signed_area_mm2, union_rings,
};
use crate::vector::label_map::LabelMap;
use crate::vector::model::{
    BoundaryGeometry, BoundaryUse, ComponentState, PointMm, VectorBoundary, VectorComponent,
    VectorContour, VectorDocument, VectorNode, VectorRegion, VectorStats, VectorWarning,
};
use crate::vector::raster_compare::compute_raster_validation;

/// Área por debajo de la cual se emite una advertencia de detalle pequeño.
/// Es una hipótesis de investigación: nunca elimina componentes por sí sola.
pub const SMALL_COMPONENT_AREA_MM2: f64 = 0.8;

/// Margen para considerar un punto dentro de los límites del diseño.
pub const BOUNDS_EPSILON_MM: f64 = 1e-4;

/// Segmento o contorno con área despreciable.
pub const MIN_CONTOUR_AREA_MM2: f64 = 1e-9;

/// Distancia mínima entre dos nodos para considerar un segmento válido.
pub const MIN_SEGMENT_LENGTH_MM: f64 = 1e-4;

/// Identificador de la región asociada a un color (`color-3` → `region-3`).
pub fn region_id_for_color(color_id: &str) -> String {
    match color_id.strip_prefix("color-") {
        Some(suffix) => format!("region-{suffix}"),
        None => format!("region-{color_id}"),
    }
}

/// Índices temporales de nodos y límites para resolver geometría.
pub struct DocumentIndex<'a> {
    pub nodes: HashMap<&'a str, &'a VectorNode>,
    pub boundaries: HashMap<&'a str, &'a VectorBoundary>,
}

impl<'a> DocumentIndex<'a> {
    pub fn new(doc: &'a VectorDocument) -> Self {
        let nodes = doc
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node))
            .collect();
        let boundaries = doc
            .boundaries
            .iter()
            .map(|boundary| (boundary.id.as_str(), boundary))
            .collect();
        Self { nodes, boundaries }
    }

    pub fn node(&self, id: &str) -> Result<&'a VectorNode, VectorError> {
        self.nodes
            .get(id)
            .copied()
            .ok_or_else(|| VectorError::Geometry(format!("nodo desconocido: {id}")))
    }

    pub fn boundary(&self, id: &str) -> Result<&'a VectorBoundary, VectorError> {
        self.boundaries
            .get(id)
            .copied()
            .ok_or_else(|| VectorError::Geometry(format!("límite desconocido: {id}")))
    }
}

/// Resuelve un contorno en su punto inicial, cadena ordenada de segmentos y si
/// la cadena cierra exactamente sobre el punto inicial.
pub fn resolve_contour(
    index: &DocumentIndex,
    contour: &VectorContour,
) -> Result<(PointMm, Vec<PathSegment>, bool), VectorError> {
    let first = contour
        .boundary_refs
        .first()
        .ok_or_else(|| VectorError::Geometry("contorno sin límites".to_string()))?;
    let first_boundary = index.boundary(&first.boundary_id)?;
    let start = if first.forward {
        index.node(&first_boundary.start_node_id)?.point()
    } else {
        index.node(&first_boundary.end_node_id)?.point()
    };

    let mut segments = Vec::with_capacity(contour.boundary_refs.len());
    let mut cursor = start;
    let mut closed = true;
    for reference in &contour.boundary_refs {
        let boundary = index.boundary(&reference.boundary_id)?;
        let start_node = index.node(&boundary.start_node_id)?;
        let end_node = index.node(&boundary.end_node_id)?;
        let (from, to) = if reference.forward {
            (start_node.point(), end_node.point())
        } else {
            (end_node.point(), start_node.point())
        };
        if !points_close(cursor, from) {
            closed = false;
        }
        let segment = match &boundary.geometry {
            BoundaryGeometry::Line => PathSegment::Line { end: to },
            BoundaryGeometry::Cubic { c1, c2 } => {
                if reference.forward {
                    PathSegment::Cubic {
                        c1: *c1,
                        c2: *c2,
                        end: to,
                    }
                } else {
                    PathSegment::Cubic {
                        c1: *c2,
                        c2: *c1,
                        end: to,
                    }
                }
            }
        };
        segments.push(segment);
        cursor = to;
    }
    if !points_close(cursor, start) {
        closed = false;
    }
    Ok((start, segments, closed))
}

/// Polilínea aplanada de un contorno, con la tolerancia física indicada.
pub fn contour_polyline(
    index: &DocumentIndex,
    contour: &VectorContour,
    tolerance_mm: f64,
) -> Result<(Vec<PointMm>, bool), VectorError> {
    let (start, segments, closed) = resolve_contour(index, contour)?;
    Ok((flatten_segments(start, &segments, tolerance_mm), closed))
}

/// Identificadores de nodo distintos usados por los contornos de un
/// componente.
pub fn component_node_ids(component: &VectorComponent, index: &DocumentIndex) -> HashSet<String> {
    let mut ids = HashSet::new();
    for contour in &component.contours {
        for reference in &contour.boundary_refs {
            if let Some(boundary) = index.boundaries.get(reference.boundary_id.as_str()) {
                ids.insert(boundary.start_node_id.clone());
                ids.insert(boundary.end_node_id.clone());
            }
        }
    }
    ids
}

/// Elimina límites sin usos y nodos que ya no referencia ningún límite.
pub fn prune_orphans(doc: &mut VectorDocument) {
    let mut referenced: HashSet<String> = HashSet::new();
    for component in &doc.components {
        for contour in &component.contours {
            for reference in &contour.boundary_refs {
                referenced.insert(reference.boundary_id.clone());
            }
        }
    }
    doc.boundaries
        .retain(|boundary| !boundary.uses.is_empty() || referenced.contains(&boundary.id));
    let mut used_nodes: HashSet<String> = HashSet::new();
    for boundary in &doc.boundaries {
        used_nodes.insert(boundary.start_node_id.clone());
        used_nodes.insert(boundary.end_node_id.clone());
    }
    doc.nodes.retain(|node| used_nodes.contains(&node.id));
}

/// Actualiza la marca `shared` y la región de cada uso según el estado real.
pub fn refresh_boundary_uses(doc: &mut VectorDocument) {
    let component_regions: HashMap<String, String> = doc
        .components
        .iter()
        .map(|component| (component.id.clone(), component.region_id.clone()))
        .collect();
    for boundary in &mut doc.boundaries {
        for usage in &mut boundary.uses {
            if let Some(region_id) = component_regions.get(&usage.component_id) {
                usage.region_id = region_id.clone();
            }
        }
        let distinct_components: HashSet<&str> = boundary
            .uses
            .iter()
            .map(|usage| usage.component_id.as_str())
            .collect();
        boundary.shared = distinct_components.len() > 1;
    }
}

/// Registra un uso de límite si no existe ya el mismo componente/contorno.
pub fn add_boundary_use(boundary: &mut VectorBoundary, usage: BoundaryUse) {
    let exists = boundary.uses.iter().any(|existing| {
        existing.component_id == usage.component_id && existing.contour_index == usage.contour_index
    });
    if !exists {
        boundary.uses.push(usage);
    }
}

/// Elimina los usos de un componente concreto en todos los límites.
pub fn remove_component_uses(doc: &mut VectorDocument, component_id: &str) {
    for boundary in &mut doc.boundaries {
        boundary
            .uses
            .retain(|usage| usage.component_id != component_id);
    }
}

/// Ordena los usos de cada límite para que el documento sea determinista.
pub fn sort_boundary_uses(doc: &mut VectorDocument) {
    for boundary in &mut doc.boundaries {
        boundary.uses.sort_by(|a, b| {
            (a.component_id.as_str(), a.contour_index, a.forward).cmp(&(
                b.component_id.as_str(),
                b.contour_index,
                b.forward,
            ))
        });
    }
}

/// Índice del contorno de mayor área absoluta (contorno exterior del
/// componente).
fn outer_contour_index(signed_areas: &[f64]) -> Option<usize> {
    signed_areas
        .iter()
        .enumerate()
        .filter(|(_, area)| area.abs() >= MIN_CONTOUR_AREA_MM2)
        .max_by(|a, b| {
            a.1.abs()
                .partial_cmp(&b.1.abs())
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        })
        .map(|(index, _)| index)
}

/// Datos derivados de un componente antes de aplicarlos al documento.
struct ComponentDerived {
    contours: Vec<VectorContour>,
    bounds_min_mm: PointMm,
    bounds_max_mm: PointMm,
    area_mm2: f64,
    node_count: u32,
    hole_count: u32,
    issues: Vec<String>,
    outer_ring: Option<Vec<PointMm>>,
    outer_area_mm2: f64,
    outer_bounds: Option<(PointMm, PointMm)>,
    parent_component_id: Option<String>,
}

fn compute_component_derived(
    doc: &VectorDocument,
    index: &DocumentIndex,
    component: &VectorComponent,
) -> Result<ComponentDerived, VectorError> {
    let tolerance = doc.transform.flatten_tolerance_mm;
    let mut polylines: Vec<Vec<PointMm>> = Vec::with_capacity(component.contours.len());
    let mut signed_areas: Vec<f64> = Vec::with_capacity(component.contours.len());
    let mut issues: Vec<String> = Vec::new();

    for (contour_index, contour) in component.contours.iter().enumerate() {
        let (points, closed) = contour_polyline(index, contour, tolerance)?;
        if !closed {
            issues.push(format!(
                "El contorno {} no está cerrado.",
                contour_index + 1
            ));
        }
        let signed = signed_area_mm2(&points);
        if points.len() < 3 || signed.abs() < MIN_CONTOUR_AREA_MM2 {
            issues.push(format!(
                "El contorno {} es degenerado (área nula).",
                contour_index + 1
            ));
        }
        if points
            .iter()
            .any(|point| !doc.transform.contains_mm(*point, BOUNDS_EPSILON_MM))
            && !issues
                .iter()
                .any(|issue| issue.contains("fuera de los límites"))
        {
            issues.push("El componente queda fuera de los límites del diseño.".to_string());
        }
        polylines.push(points);
        signed_areas.push(signed);
    }

    let outer_index = outer_contour_index(&signed_areas);
    let outer_positive = outer_index
        .map(|index| signed_areas[index] >= 0.0)
        .unwrap_or(true);

    let mut contours = Vec::with_capacity(component.contours.len());
    let mut net_area = 0.0;
    let mut hole_count = 0u32;
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for (contour_index, contour) in component.contours.iter().enumerate() {
        let signed = signed_areas[contour_index];
        let is_hole = signed.abs() >= MIN_CONTOUR_AREA_MM2 && (signed >= 0.0) != outer_positive;
        let area = signed.abs();
        if is_hole {
            net_area -= area;
            hole_count += 1;
        } else {
            net_area += area;
        }
        for point in &polylines[contour_index] {
            min_x = min_x.min(point.x);
            min_y = min_y.min(point.y);
            max_x = max_x.max(point.x);
            max_y = max_y.max(point.y);
        }
        contours.push(VectorContour {
            boundary_refs: contour.boundary_refs.clone(),
            is_hole,
            signed_area_mm2: signed,
            area_mm2: area,
        });
    }

    if net_area < -MIN_CONTOUR_AREA_MM2 {
        issues.push("El área de los huecos supera el área exterior.".to_string());
    }
    let area_mm2 = net_area.max(0.0);

    let mut derived = ComponentDerived {
        contours,
        bounds_min_mm: PointMm::new(
            if min_x.is_finite() { min_x } else { 0.0 },
            if min_y.is_finite() { min_y } else { 0.0 },
        ),
        bounds_max_mm: PointMm::new(
            if max_x.is_finite() { max_x } else { 0.0 },
            if max_y.is_finite() { max_y } else { 0.0 },
        ),
        area_mm2,
        node_count: component_node_ids(component, index).len() as u32,
        hole_count,
        issues,
        outer_ring: None,
        outer_area_mm2: 0.0,
        outer_bounds: None,
        parent_component_id: None,
    };

    if let Some(outer) = outer_index {
        let ring = &polylines[outer];
        for (contour_index, contour) in derived.contours.iter().enumerate() {
            if !contour.is_hole {
                continue;
            }
            if let Some(point) = polylines[contour_index].first().copied()
                && !point_inside_ring(point, ring)?
            {
                derived.issues.push(format!(
                    "El hueco {} no está dentro del contorno exterior.",
                    contour_index + 1
                ));
            }
        }
        derived.outer_bounds = bounds_mm(ring);
        derived.outer_area_mm2 = signed_areas[outer].abs();
        derived.outer_ring = Some(ring.clone());
    }

    // Autointersecciones y solapamientos internos: la unión con Clipper2 debe
    // conservar exactamente el área neta.
    if !polylines.is_empty() {
        let union = union_rings(&polylines, FillRule::NonZero)?;
        let mut union_signed_area = 0.0;
        for ring in &union {
            union_signed_area += ring_signed_area_clipper_mm2(ring)?;
        }
        let union_area = union_signed_area.abs();
        let tolerance_area = 1e-6_f64.max(derived.area_mm2 * 1e-6);
        if (union_area - derived.area_mm2).abs() > tolerance_area {
            derived
                .issues
                .push("Autointersección o solapamiento interno detectado.".to_string());
        }
    }

    // Segmentos sin longitud.
    let mut seen_boundaries: HashSet<&str> = HashSet::new();
    for contour in &component.contours {
        for reference in &contour.boundary_refs {
            if !seen_boundaries.insert(reference.boundary_id.as_str()) {
                continue;
            }
            if let Some(boundary) = index.boundaries.get(reference.boundary_id.as_str())
                && matches!(boundary.geometry, BoundaryGeometry::Line)
            {
                let start = index.node(&boundary.start_node_id)?.point();
                let end = index.node(&boundary.end_node_id)?.point();
                let length = ((start.x - end.x).powi(2) + (start.y - end.y).powi(2)).sqrt();
                if length <= MIN_SEGMENT_LENGTH_MM {
                    derived.issues.push(format!(
                        "El límite {} no tiene longitud suficiente.",
                        boundary.id
                    ));
                }
            }
        }
    }

    Ok(derived)
}

fn compute_all_derived(doc: &VectorDocument) -> Result<Vec<ComponentDerived>, VectorError> {
    let index = DocumentIndex::new(doc);
    let mut derived = Vec::with_capacity(doc.components.len());
    for component in &doc.components {
        derived.push(compute_component_derived(doc, &index, component)?);
    }

    // Anidamiento: el componente contenedor más pequeño cuyo anillo exterior
    // contiene el anillo exterior del componente actual.
    for i in 0..derived.len() {
        let Some(ring) = derived[i].outer_ring.as_ref() else {
            continue;
        };
        let Some(point) = ring.first().copied() else {
            continue;
        };
        let Some((min, max)) = derived[i].outer_bounds else {
            continue;
        };
        let own_area = derived[i].outer_area_mm2;
        let mut best: Option<(usize, f64)> = None;
        for (j, other) in derived.iter().enumerate() {
            if i == j {
                continue;
            }
            if other.outer_area_mm2 <= own_area + 1e-9 {
                continue;
            }
            let Some((outer_min, outer_max)) = other.outer_bounds else {
                continue;
            };
            if min.x < outer_min.x - 1e-6
                || min.y < outer_min.y - 1e-6
                || max.x > outer_max.x + 1e-6
                || max.y > outer_max.y + 1e-6
            {
                continue;
            }
            let Some(other_ring) = other.outer_ring.as_ref() else {
                continue;
            };
            if point_inside_ring(point, other_ring)?
                && best
                    .map(|(_, area)| other.outer_area_mm2 < area)
                    .unwrap_or(true)
            {
                best = Some((j, other.outer_area_mm2));
            }
        }
        derived[i].parent_component_id = best.map(|(j, _)| doc.components[j].id.clone());
    }
    Ok(derived)
}

fn apply_derived(doc: &mut VectorDocument, derived: Vec<ComponentDerived>) {
    for (component, data) in doc.components.iter_mut().zip(derived) {
        component.contours = data.contours;
        component.bounds_min_mm = data.bounds_min_mm;
        component.bounds_max_mm = data.bounds_max_mm;
        component.area_mm2 = data.area_mm2;
        component.node_count = data.node_count;
        component.hole_count = data.hole_count;
        component.state = if data.issues.is_empty() {
            ComponentState::Valid
        } else {
            ComponentState::Warning
        };
        component.issues = data.issues;
        component.parent_component_id = data.parent_component_id;
    }
}

fn rebuild_regions_and_palette(doc: &mut VectorDocument) {
    let mut per_color: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, component) in doc.components.iter().enumerate() {
        per_color
            .entry(component.color_id.clone())
            .or_default()
            .push(index);
    }

    let index = DocumentIndex::new(doc);
    let mut regions: Vec<VectorRegion> = Vec::new();
    for color in &doc.palette {
        let Some(component_indexes) = per_color.get(&color.id) else {
            continue;
        };
        if component_indexes.is_empty() {
            continue;
        }
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut node_ids: HashSet<String> = HashSet::new();
        let mut component_ids = Vec::with_capacity(component_indexes.len());
        let mut area_mm2 = 0.0;
        let mut hole_count = 0u32;
        let mut warnings = Vec::new();
        for &component_index in component_indexes {
            let component = &doc.components[component_index];
            component_ids.push(component.id.clone());
            area_mm2 += component.area_mm2;
            hole_count += component.hole_count;
            min_x = min_x.min(component.bounds_min_mm.x);
            min_y = min_y.min(component.bounds_min_mm.y);
            max_x = max_x.max(component.bounds_max_mm.x);
            max_y = max_y.max(component.bounds_max_mm.y);
            node_ids.extend(component_node_ids(component, &index));
            if component.area_mm2 < SMALL_COMPONENT_AREA_MM2 {
                warnings.push(format!(
                    "El componente {} mide {:.2} mm²; revisa si el detalle es intencional.",
                    component.id, component.area_mm2
                ));
            }
        }
        regions.push(VectorRegion {
            id: region_id_for_color(&color.id),
            color_id: color.id.clone(),
            component_count: component_indexes.len() as u32,
            component_ids,
            bounds_min_mm: PointMm::new(
                if min_x.is_finite() { min_x } else { 0.0 },
                if min_y.is_finite() { min_y } else { 0.0 },
            ),
            bounds_max_mm: PointMm::new(
                if max_x.is_finite() { max_x } else { 0.0 },
                if max_y.is_finite() { max_y } else { 0.0 },
            ),
            area_mm2,
            node_count: node_ids.len() as u32,
            hole_count,
            warnings,
        });
    }
    drop(index);
    doc.regions = regions;

    for color in &mut doc.palette {
        color.component_count = doc
            .components
            .iter()
            .filter(|component| component.color_id == color.id)
            .count() as u32;
    }
}

fn color_hex(doc: &VectorDocument, color_id: &str) -> String {
    doc.palette
        .iter()
        .find(|color| color.id == color_id)
        .map(|color| format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b))
        .unwrap_or_else(|| color_id.to_string())
}

fn rebuild_stats_and_warnings(doc: &mut VectorDocument) {
    let design_area = doc.transform.design_width_mm * doc.transform.design_height_mm;
    let previous = std::mem::replace(&mut doc.stats, VectorStats::empty(design_area));
    let mut stats = VectorStats::empty(design_area);
    stats.partial_alpha_pixels = previous.partial_alpha_pixels;
    stats.excluded_partial_alpha_pixels = previous.excluded_partial_alpha_pixels;
    stats.transparent_pixels = previous.transparent_pixels;

    stats.color_count = doc
        .palette
        .iter()
        .filter(|color| color.component_count > 0)
        .count() as u32;
    stats.region_count = doc.regions.len() as u32;
    stats.component_count = doc.components.len() as u32;
    stats.boundary_count = doc.boundaries.len() as u32;
    stats.shared_boundary_count = doc.boundaries.iter().filter(|b| b.shared).count() as u32;
    stats.hole_count = doc.components.iter().map(|c| c.hole_count).sum();
    stats.contour_count = doc
        .components
        .iter()
        .map(|component| component.contours.len() as u32)
        .sum();
    stats.total_area_mm2 = doc.components.iter().map(|c| c.area_mm2).sum();
    stats.small_component_count = doc
        .components
        .iter()
        .filter(|component| component.area_mm2 < SMALL_COMPONENT_AREA_MM2)
        .count() as u32;
    stats.topological_problem_count = doc
        .components
        .iter()
        .map(|component| component.issues.len() as u32)
        .sum();

    let mut used_nodes: HashSet<String> = HashSet::new();
    {
        let index = DocumentIndex::new(doc);
        for component in &doc.components {
            used_nodes.extend(component_node_ids(component, &index));
        }
    }
    stats.node_count = used_nodes.len() as u32;

    let mut warnings: Vec<VectorWarning> = Vec::new();
    for component in &doc.components {
        if component.area_mm2 < SMALL_COMPONENT_AREA_MM2 {
            warnings.push(VectorWarning {
                code: "small_component".to_string(),
                message: format!(
                    "El componente {} ({}) mide {:.3} mm²; revisa si el detalle es intencional.",
                    component.id,
                    color_hex(doc, &component.color_id),
                    component.area_mm2
                ),
                component_id: Some(component.id.clone()),
                color_id: Some(component.color_id.clone()),
            });
        }
        for issue in &component.issues {
            warnings.push(VectorWarning {
                code: "geometry".to_string(),
                message: format!("{}: {}", component.id, issue),
                component_id: Some(component.id.clone()),
                color_id: Some(component.color_id.clone()),
            });
        }
    }
    if stats.partial_alpha_pixels > 0 {
        warnings.push(VectorWarning {
            code: "partial_alpha".to_string(),
            message: format!(
                "{} píxeles semitransparentes detectados; {} quedan fuera con el umbral de alfa {}.",
                stats.partial_alpha_pixels,
                stats.excluded_partial_alpha_pixels,
                doc.settings.alpha_threshold
            ),
            component_id: None,
            color_id: None,
        });
    }
    let validation = &doc.raster_validation;
    let worst_iou = validation
        .colors
        .iter()
        .map(|color| color.iou)
        .fold(1.0_f64, f64::min);
    if validation.mismatch_ratio > 0.01 || worst_iou < 0.98 {
        warnings.push(VectorWarning {
            code: "raster_mismatch".to_string(),
            message: format!(
                "La reconstrucción raster difiere del resultado procesado en {} píxeles ({:.2} %); IoU mínimo por color: {:.3}.",
                validation.mismatched_pixels,
                validation.mismatch_ratio * 100.0,
                worst_iou
            ),
            component_id: None,
            color_id: None,
        });
    }

    doc.stats = stats;
    doc.warnings = warnings;
}

/// Recalcula todo el estado derivado del documento: validación geométrica,
/// anidamiento, regiones, paleta, comparación raster (si hay mapa de
/// etiquetas), estadísticas y advertencias.
pub fn rebuild_document(
    doc: &mut VectorDocument,
    label_map: Option<&LabelMap>,
) -> Result<(), VectorError> {
    prune_orphans(doc);
    refresh_boundary_uses(doc);
    sort_boundary_uses(doc);
    let derived = compute_all_derived(doc)?;
    apply_derived(doc, derived);
    prune_orphans(doc);
    rebuild_regions_and_palette(doc);
    if let Some(map) = label_map {
        doc.raster_validation = compute_raster_validation(doc, map)?;
    }
    rebuild_stats_and_warnings(doc);
    Ok(())
}
