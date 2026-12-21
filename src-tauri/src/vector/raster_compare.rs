//! Validación de ida y vuelta: reconstruye el documento vectorial sobre la
//! resolución original del raster y lo compara con el mapa de etiquetas usado
//! como entrada, midiendo cobertura, IoU, componentes y huecos por color.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::vector::document::{DocumentIndex, contour_polyline};
use crate::vector::error::VectorError;
use crate::vector::label_map::{
    LabelMap, OUTSIDE, count_connected_components, count_enclosed_holes,
};
use crate::vector::model::{ColorComparison, RasterValidation, VectorDocument};

/// Rellena un componente en el buffer de etiquetas mediante barrido por
/// filas con regla de llenado `nonzero` sobre sus anillos aplanados en
/// píxeles. Los píxeles se evalúan en su centro `(x + 0.5, y + 0.5)`.
fn fill_rings_scanline(
    labels: &mut [u32],
    width: u32,
    height: u32,
    rings: &[Vec<(f64, f64)>],
    label: u32,
) {
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for ring in rings {
        for &(_, y) in ring {
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    if !min_y.is_finite() || !max_y.is_finite() {
        return;
    }
    let first_row = ((min_y - 0.5).floor() as i64).clamp(0, height as i64 - 1) as u32;
    let last_row = ((max_y - 0.5).ceil() as i64).clamp(0, height as i64 - 1) as u32;

    let mut crossings: Vec<(f64, i32)> = Vec::new();
    for row in first_row..=last_row {
        let py = row as f64 + 0.5;
        crossings.clear();
        for ring in rings {
            let count = ring.len();
            if count < 3 {
                continue;
            }
            for i in 0..count {
                let (ax, ay) = ring[i];
                let (bx, by) = ring[(i + 1) % count];
                let upward = ay <= py && by > py;
                let downward = by <= py && ay > py;
                if !upward && !downward {
                    continue;
                }
                let t = (py - ay) / (by - ay);
                let x = ax + t * (bx - ax);
                crossings.push((x, if upward { 1 } else { -1 }));
            }
        }
        if crossings.len() < 2 {
            continue;
        }
        crossings.sort_by(|a, b| {
            a.0.partial_cmp(&b.0)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.1.cmp(&b.1))
        });

        let mut winding = 0i32;
        let mut span_start: Option<f64> = None;
        let row_offset = row as usize * width as usize;
        for &(x, direction) in &crossings {
            if winding == 0 {
                span_start = Some(x);
            }
            winding += direction;
            if winding == 0
                && let Some(start) = span_start.take()
            {
                let first_column = ((start - 0.5).ceil() as i64).clamp(0, width as i64);
                let last_column = ((x - 0.5).ceil() as i64).clamp(0, width as i64);
                for column in first_column..last_column {
                    labels[row_offset + column as usize] = label;
                }
            }
        }
    }
}

/// Calcula la comparación raster completa del documento frente a su mapa de
/// etiquetas de origen.
pub fn compute_raster_validation(
    doc: &VectorDocument,
    map: &LabelMap,
) -> Result<RasterValidation, VectorError> {
    let width = map.width;
    let height = map.height;
    if doc.transform.raster_width_px != width || doc.transform.raster_height_px != height {
        return Err(VectorError::Geometry(
            "las dimensiones del documento no coinciden con el raster de origen".to_string(),
        ));
    }

    let index = DocumentIndex::new(doc);
    let tolerance = doc.transform.flatten_tolerance_mm;
    let mut vector_labels = vec![OUTSIDE; map.labels.len()];

    for component in &doc.components {
        let Some(color) = doc
            .palette
            .iter()
            .find(|color| color.id == component.color_id)
        else {
            continue;
        };
        let mut rings_px: Vec<Vec<(f64, f64)>> = Vec::new();
        for contour in &component.contours {
            let (points_mm, _) = contour_polyline(&index, contour, tolerance)?;
            let ring: Vec<(f64, f64)> = points_mm
                .iter()
                .map(|point| doc.transform.mm_to_px(*point))
                .collect();
            if ring.len() >= 3 {
                rings_px.push(ring);
            }
        }
        if rings_px.is_empty() {
            continue;
        }
        fill_rings_scanline(
            &mut vector_labels,
            width,
            height,
            &rings_px,
            color.raster_label,
        );
    }
    drop(index);

    let color_count = doc.palette.len();
    let mut raster_counts = vec![0u32; color_count];
    let mut vector_counts = vec![0u32; color_count];
    let mut matching_counts = vec![0u32; color_count];
    let label_to_index: HashMap<u32, usize> = doc
        .palette
        .iter()
        .enumerate()
        .map(|(index, color)| (color.raster_label, index))
        .collect();

    let mut mismatched = 0u32;
    for (pixel_index, &source_label) in map.labels.iter().enumerate() {
        let vector_label = vector_labels[pixel_index];
        if source_label != vector_label {
            mismatched += 1;
        }
        if source_label != OUTSIDE
            && let Some(&color_index) = label_to_index.get(&source_label)
        {
            raster_counts[color_index] += 1;
            if vector_label == source_label {
                matching_counts[color_index] += 1;
            }
        }
        if vector_label != OUTSIDE
            && let Some(&color_index) = label_to_index.get(&vector_label)
        {
            vector_counts[color_index] += 1;
        }
    }

    let mut colors = Vec::new();
    for (color_index, color) in doc.palette.iter().enumerate() {
        let vector_components: Vec<&crate::vector::model::VectorComponent> = doc
            .components
            .iter()
            .filter(|component| component.color_id == color.id)
            .collect();
        let vector_components_count = vector_components.len() as u32;
        let raster_pixels = raster_counts[color_index];
        if raster_pixels == 0 && vector_components_count == 0 {
            continue;
        }
        let vector_pixels = vector_counts[color_index];
        let matching_pixels = matching_counts[color_index];
        let union = raster_pixels + vector_pixels - matching_pixels;
        let iou = if union == 0 {
            1.0
        } else {
            matching_pixels as f64 / union as f64
        };
        let coverage_difference = if raster_pixels == 0 {
            1.0
        } else {
            (vector_pixels as f64 - raster_pixels as f64).abs() / raster_pixels as f64
        };
        colors.push(ColorComparison {
            color_id: color.id.clone(),
            raster_pixels,
            vector_pixels,
            matching_pixels,
            iou,
            coverage_difference,
            raster_components: count_connected_components(map, color.raster_label),
            vector_components: vector_components_count,
            raster_holes: count_enclosed_holes(map, color.raster_label),
            vector_holes: vector_components.iter().map(|c| c.hole_count).sum(),
        });
    }

    let total_pixels = width * height;
    let mismatch_ratio = if total_pixels == 0 {
        0.0
    } else {
        mismatched as f64 / total_pixels as f64
    };

    Ok(RasterValidation {
        total_pixels,
        mismatched_pixels: mismatched,
        mismatch_ratio,
        colors,
        checked_against_revision: doc.raster_revision,
    })
}
