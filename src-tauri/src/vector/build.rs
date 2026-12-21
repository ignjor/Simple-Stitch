//! Construcción del documento vectorial propio a partir de la salida de
//! VTracer (`VectorDoc`).
//!
//! Cada forma de VTracer es un componente conectado con su color exacto. Los
//! segmentos entre nodos se convierten en límites con identidad propia: si dos
//! regiones comparten una frontera, ambas referencian el mismo límite (una en
//! sentido inverso), de modo que editarlo actualiza las dos geometrías.

use std::collections::HashMap;

use vtracer::ir::{MultiPath, PathCmd, VectorDoc};

use crate::vector::document::{add_boundary_use, rebuild_document, region_id_for_color};
use crate::vector::error::VectorError;
use crate::vector::exact_frontend::{VECTOR_BASE_VERSION, VectorizationOptions};
use crate::vector::geometry::points_close;
use crate::vector::label_map::{AlphaReport, LabelMap};
use crate::vector::model::{
    BoundaryGeometry, BoundaryRef, BoundaryUse, ComponentState, NodeType, PointMm,
    RasterToDesignTransform, RasterValidation, VECTOR_SCHEMA_VERSION, VectorBoundary, VectorColor,
    VectorComponent, VectorContour, VectorDocument, VectorNode, VectorStats, VectorizationSettings,
};

/// Unidades de cuantización por milímetro para identificar puntos iguales
/// entre contornos (1 nanómetro).
const POINT_QUANTIZATION_PER_MM: f64 = 1_000_000.0;

type QuantizedPoint = (i64, i64);

fn point_key(point: PointMm) -> QuantizedPoint {
    (
        (point.x * POINT_QUANTIZATION_PER_MM).round() as i64,
        (point.y * POINT_QUANTIZATION_PER_MM).round() as i64,
    )
}

/// Clave canónica sin orientación de un segmento elemental entre dos nodos.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct AtomKey {
    cubic: bool,
    a: QuantizedPoint,
    c1: QuantizedPoint,
    c2: QuantizedPoint,
    b: QuantizedPoint,
}

#[derive(Debug, Clone, Copy)]
enum AtomGeometry {
    Line,
    Cubic { c1: PointMm, c2: PointMm },
}

#[derive(Debug, Clone, Copy)]
struct RawAtom {
    start: PointMm,
    end: PointMm,
    geometry: AtomGeometry,
}

/// Devuelve la clave canónica del átomo y si su orientación natural
/// (`start → end`) coincide con esa dirección canónica.
fn canonical_atom_key(atom: &RawAtom) -> (AtomKey, bool) {
    let a = point_key(atom.start);
    let b = point_key(atom.end);
    match atom.geometry {
        AtomGeometry::Line => {
            let forward = AtomKey {
                cubic: false,
                a,
                c1: a,
                c2: b,
                b,
            };
            let reverse = AtomKey {
                cubic: false,
                a: b,
                c1: b,
                c2: a,
                b: a,
            };
            if forward <= reverse {
                (forward, true)
            } else {
                (reverse, false)
            }
        }
        AtomGeometry::Cubic { c1, c2 } => {
            let k1 = point_key(c1);
            let k2 = point_key(c2);
            let forward = AtomKey {
                cubic: true,
                a,
                c1: k1,
                c2: k2,
                b,
            };
            let reverse = AtomKey {
                cubic: true,
                a: b,
                c1: k2,
                c2: k1,
                b: a,
            };
            if forward <= reverse {
                (forward, true)
            } else {
                (reverse, false)
            }
        }
    }
}

/// Descompone los subtrazados de una forma en contornos de átomos en
/// milímetros, conservando el sentido de recorrido de VTracer.
fn shape_atoms(path: &MultiPath, transform: &RasterToDesignTransform) -> Vec<Vec<RawAtom>> {
    let mut contours: Vec<Vec<RawAtom>> = Vec::new();
    for subpath in &path.subpaths {
        let mut atoms: Vec<RawAtom> = Vec::new();
        let mut start: Option<PointMm> = None;
        let mut current: Option<PointMm> = None;
        for command in &subpath.commands {
            match *command {
                PathCmd::MoveTo(point) => {
                    let mm = transform.px_to_mm(point.x, point.y);
                    start = Some(mm);
                    current = Some(mm);
                }
                PathCmd::LineTo(point) => {
                    if let Some(from) = current {
                        let to = transform.px_to_mm(point.x, point.y);
                        if !points_close(from, to) {
                            atoms.push(RawAtom {
                                start: from,
                                end: to,
                                geometry: AtomGeometry::Line,
                            });
                        }
                        current = Some(to);
                    }
                }
                PathCmd::CubicTo(c1, c2, point) => {
                    if let Some(from) = current {
                        let to = transform.px_to_mm(point.x, point.y);
                        atoms.push(RawAtom {
                            start: from,
                            end: to,
                            geometry: AtomGeometry::Cubic {
                                c1: transform.px_to_mm(c1.x, c1.y),
                                c2: transform.px_to_mm(c2.x, c2.y),
                            },
                        });
                        current = Some(to);
                    }
                }
                PathCmd::Close => {
                    if let (Some(from), Some(to)) = (current, start)
                        && !points_close(from, to)
                    {
                        atoms.push(RawAtom {
                            start: from,
                            end: to,
                            geometry: AtomGeometry::Line,
                        });
                        current = Some(to);
                    }
                }
            }
        }
        if let (Some(from), Some(to)) = (current, start)
            && !points_close(from, to)
        {
            atoms.push(RawAtom {
                start: from,
                end: to,
                geometry: AtomGeometry::Line,
            });
        }
        if !atoms.is_empty() {
            contours.push(atoms);
        }
    }
    contours
}

fn intern_node(
    point: PointMm,
    nodes: &mut Vec<VectorNode>,
    node_keys: &mut HashMap<QuantizedPoint, usize>,
) -> String {
    let key = point_key(point);
    if let Some(&index) = node_keys.get(&key) {
        return nodes[index].id.clone();
    }
    let id = format!("node-{}", nodes.len());
    nodes.push(VectorNode {
        id: id.clone(),
        x_mm: point.x,
        y_mm: point.y,
        node_type: NodeType::Corner,
    });
    node_keys.insert(key, nodes.len() - 1);
    id
}

/// Clasifica cada nodo como esquina o curva suave según la continuidad de las
/// manijas Bézier de los límites cúbicos que inciden en él.
fn classify_nodes(nodes: &mut [VectorNode], boundaries: &[VectorBoundary]) {
    let node_index: HashMap<&str, usize> = nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.as_str(), index))
        .collect();
    let mut handles: Vec<Vec<(f64, f64)>> = vec![Vec::new(); nodes.len()];
    for boundary in boundaries {
        let Some(&start_index) = node_index.get(boundary.start_node_id.as_str()) else {
            continue;
        };
        let Some(&end_index) = node_index.get(boundary.end_node_id.as_str()) else {
            continue;
        };
        if let BoundaryGeometry::Cubic { c1, c2 } = &boundary.geometry {
            let start_node = &nodes[start_index];
            let end_node = &nodes[end_index];
            handles[start_index].push((c1.x - start_node.x_mm, c1.y - start_node.y_mm));
            handles[end_index].push((c2.x - end_node.x_mm, c2.y - end_node.y_mm));
        }
    }
    drop(node_index);
    for (index, node) in nodes.iter_mut().enumerate() {
        let list = &handles[index];
        let mut smooth = false;
        'outer: for i in 0..list.len() {
            for j in (i + 1)..list.len() {
                let (ax, ay) = list[i];
                let (bx, by) = list[j];
                let length_a = (ax * ax + ay * ay).sqrt();
                let length_b = (bx * bx + by * by).sqrt();
                if length_a <= 1e-9 || length_b <= 1e-9 {
                    continue;
                }
                let dot = (ax * bx + ay * by) / (length_a * length_b);
                if dot <= -0.92 {
                    smooth = true;
                    break 'outer;
                }
            }
        }
        node.node_type = if smooth {
            NodeType::Smooth
        } else {
            NodeType::Corner
        };
    }
}

/// Entrada para construir el documento desde la salida de VTracer.
pub struct DocumentBuildInput<'a> {
    pub source_id: &'a str,
    pub raster_revision: u64,
    pub transform: RasterToDesignTransform,
    pub options: &'a VectorizationOptions,
    pub alpha_report: AlphaReport,
    pub map: &'a LabelMap,
}

pub fn build_vector_document(
    vector_doc: &VectorDoc,
    input: &DocumentBuildInput,
) -> Result<VectorDocument, VectorError> {
    let mut palette: Vec<VectorColor> = Vec::new();
    let mut color_by_rgb: HashMap<[u8; 3], usize> = HashMap::new();
    for (label_index, rgb) in input.map.rgb.iter().enumerate() {
        if input.map.pixel_counts[label_index] == 0 {
            continue;
        }
        let index = palette.len();
        palette.push(VectorColor {
            id: format!("color-{label_index}"),
            r: rgb[0],
            g: rgb[1],
            b: rgb[2],
            a: input.map.palette_rgba[label_index][3],
            raster_label: label_index as u32,
            display_order: index as u32,
            component_count: 0,
        });
        color_by_rgb.insert(*rgb, index);
    }

    let mut nodes: Vec<VectorNode> = Vec::new();
    let mut node_keys: HashMap<QuantizedPoint, usize> = HashMap::new();
    let mut boundaries: Vec<VectorBoundary> = Vec::new();
    let mut boundary_keys: HashMap<AtomKey, (usize, bool)> = HashMap::new();
    let mut components: Vec<VectorComponent> = Vec::new();
    let mut per_color_counter: HashMap<usize, u32> = HashMap::new();

    for shape in &vector_doc.shapes {
        let color = shape.paint.color();
        let rgb = [color.r, color.g, color.b];
        let Some(&color_index) = color_by_rgb.get(&rgb) else {
            return Err(VectorError::Tracing(format!(
                "VTracer generó un color ajeno a la paleta: #{:02x}{:02x}{:02x}",
                rgb[0], rgb[1], rgb[2]
            )));
        };
        let raw_contours = shape_atoms(&shape.path, &input.transform);
        if raw_contours.is_empty() {
            continue;
        }
        let color_id = palette[color_index].id.clone();
        let region_id = region_id_for_color(&color_id);
        let counter = per_color_counter.entry(color_index).or_insert(0);
        let component_id = format!("comp-{color_index}-{}", *counter);
        *counter += 1;

        let mut contours: Vec<VectorContour> = Vec::with_capacity(raw_contours.len());
        for (contour_index, atoms) in raw_contours.into_iter().enumerate() {
            let mut refs: Vec<BoundaryRef> = Vec::with_capacity(atoms.len());
            let mut used: Vec<(usize, bool)> = Vec::with_capacity(atoms.len());
            for atom in atoms {
                let (key, atom_is_canonical) = canonical_atom_key(&atom);
                let existing = boundary_keys.get(&key).copied();
                let (boundary_index, forward) = match existing {
                    Some((index, stored_is_canonical)) => {
                        let forward = if atom_is_canonical {
                            stored_is_canonical
                        } else {
                            !stored_is_canonical
                        };
                        (index, forward)
                    }
                    None => {
                        let start_node_id = intern_node(atom.start, &mut nodes, &mut node_keys);
                        let end_node_id = intern_node(atom.end, &mut nodes, &mut node_keys);
                        let geometry = match atom.geometry {
                            AtomGeometry::Line => BoundaryGeometry::Line,
                            AtomGeometry::Cubic { c1, c2 } => BoundaryGeometry::Cubic { c1, c2 },
                        };
                        let index = boundaries.len();
                        boundaries.push(VectorBoundary {
                            id: format!("boundary-{index}"),
                            start_node_id,
                            end_node_id,
                            geometry,
                            uses: Vec::new(),
                            shared: false,
                        });
                        boundary_keys.insert(key, (index, atom_is_canonical));
                        (index, true)
                    }
                };
                refs.push(BoundaryRef {
                    boundary_id: boundaries[boundary_index].id.clone(),
                    forward,
                });
                used.push((boundary_index, forward));
            }
            for (boundary_index, forward) in used {
                add_boundary_use(
                    &mut boundaries[boundary_index],
                    BoundaryUse {
                        region_id: region_id.clone(),
                        component_id: component_id.clone(),
                        contour_index: contour_index as u32,
                        forward,
                    },
                );
            }
            contours.push(VectorContour {
                boundary_refs: refs,
                is_hole: false,
                signed_area_mm2: 0.0,
                area_mm2: 0.0,
            });
        }

        components.push(VectorComponent {
            id: component_id,
            region_id,
            color_id,
            contours,
            parent_component_id: None,
            bounds_min_mm: PointMm::new(0.0, 0.0),
            bounds_max_mm: PointMm::new(0.0, 0.0),
            area_mm2: 0.0,
            node_count: 0,
            hole_count: 0,
            state: ComponentState::Valid,
            issues: Vec::new(),
        });
    }

    classify_nodes(&mut nodes, &boundaries);

    let design_area = input.transform.design_width_mm * input.transform.design_height_mm;
    let mut stats = VectorStats::empty(design_area);
    stats.partial_alpha_pixels = input.alpha_report.partial_alpha_pixels;
    stats.excluded_partial_alpha_pixels = input.alpha_report.excluded_partial_alpha_pixels;
    stats.transparent_pixels = input.alpha_report.transparent_pixels;

    let settings = VectorizationSettings {
        alpha_threshold: input.options.alpha_threshold,
        fit_mode: input.options.fit_mode.as_str().to_string(),
        simplify_px: input.options.simplify_px,
        corner_threshold_deg: input.options.corner_threshold_deg,
        length_threshold_px: input.options.length_threshold_px,
        splice_threshold_deg: input.options.splice_threshold_deg,
        vector_base_version: VECTOR_BASE_VERSION.to_string(),
    };

    let mut document = VectorDocument {
        id: format!("doc-{}-r{}", input.source_id, input.raster_revision),
        schema_version: VECTOR_SCHEMA_VERSION,
        source_id: input.source_id.to_string(),
        raster_revision: input.raster_revision,
        settings,
        transform: input.transform.clone(),
        palette,
        regions: Vec::new(),
        components,
        nodes,
        boundaries,
        stats,
        warnings: Vec::new(),
        raster_validation: RasterValidation::default(),
        revision: 0,
    };
    rebuild_document(&mut document, Some(input.map))?;
    Ok(document)
}
