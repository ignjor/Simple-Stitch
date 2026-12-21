//! Geometría pura del documento vectorial: aplanado adaptativo de curvas,
//! áreas, límites y puente validado hacia Clipper2.
//!
//! Todas las coordenadas de entrada y salida están en milímetros del diseño.
//! Clipper2 trabaja con enteros de alta precisión (`i64`); la escala de
//! conversión está centralizada aquí y se comprueba en ambos sentidos.

use clipper2_rust::core::{FillRule, Path64, Paths64, Point64};
use clipper2_rust::{
    PointInPolygonResult, area, point_in_polygon, simplify_paths, union_subjects_64,
};

use crate::vector::error::VectorError;
use crate::vector::model::PointMm;

/// Unidades enteras de Clipper2 por milímetro.
pub const CLIPPER_UNITS_PER_MM: f64 = 1_000_000.0;

/// Límite absoluto de coordenadas en milímetros antes de convertir a enteros.
const MAX_ABS_MM: f64 = 1.0e9;

/// Profundidad máxima de subdivisión de una curva Bézier cúbica.
const FLATTEN_MAX_DEPTH: u32 = 16;

/// Segmento tipado de un contorno, con el punto final absoluto.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathSegment {
    Line {
        end: PointMm,
    },
    Cubic {
        c1: PointMm,
        c2: PointMm,
        end: PointMm,
    },
}

pub(crate) fn points_close(a: PointMm, b: PointMm) -> bool {
    (a.x - b.x).abs() <= 1e-9 && (a.y - b.y).abs() <= 1e-9
}

fn midpoint(a: PointMm, b: PointMm) -> PointMm {
    PointMm {
        x: (a.x + b.x) / 2.0,
        y: (a.y + b.y) / 2.0,
    }
}

fn distance_to_line(point: PointMm, a: PointMm, b: PointMm) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length = (dx * dx + dy * dy).sqrt();
    if length <= 1e-12 {
        return ((point.x - a.x).powi(2) + (point.y - a.y).powi(2)).sqrt();
    }
    ((point.x - a.x) * dy - (point.y - a.y) * dx).abs() / length
}

fn cubic_is_flat(p0: PointMm, c1: PointMm, c2: PointMm, p3: PointMm, tolerance: f64) -> bool {
    distance_to_line(c1, p0, p3) <= tolerance && distance_to_line(c2, p0, p3) <= tolerance
}

/// Aplana una curva Bézier cúbica de forma determinista y conservando los
/// extremos. Subdivide por De Casteljau hasta que la curva es plana dentro de
/// la tolerancia física indicada.
pub fn flatten_cubic(
    p0: PointMm,
    c1: PointMm,
    c2: PointMm,
    p3: PointMm,
    tolerance_mm: f64,
    out: &mut Vec<PointMm>,
) {
    let tolerance = if tolerance_mm.is_finite() && tolerance_mm > 0.0 {
        tolerance_mm
    } else {
        1e-4
    };
    flatten_cubic_recursive(p0, c1, c2, p3, tolerance, 0, out);
}

fn flatten_cubic_recursive(
    p0: PointMm,
    c1: PointMm,
    c2: PointMm,
    p3: PointMm,
    tolerance: f64,
    depth: u32,
    out: &mut Vec<PointMm>,
) {
    if depth >= FLATTEN_MAX_DEPTH || cubic_is_flat(p0, c1, c2, p3, tolerance) {
        let last = out.last().copied().unwrap_or(p0);
        if !points_close(last, p3) {
            out.push(p3);
        }
        return;
    }
    let p01 = midpoint(p0, c1);
    let p12 = midpoint(c1, c2);
    let p23 = midpoint(c2, p3);
    let p012 = midpoint(p01, p12);
    let p123 = midpoint(p12, p23);
    let middle = midpoint(p012, p123);
    flatten_cubic_recursive(p0, p01, p012, middle, tolerance, depth + 1, out);
    flatten_cubic_recursive(middle, p123, p23, p3, tolerance, depth + 1, out);
}

/// Convierte una cadena de segmentos en una polilínea aplanada.
///
/// La polilínea incluye el punto inicial y el final de cada segmento. Los
/// segmentos de longitud nula no añaden puntos duplicados.
pub fn flatten_segments(
    start: PointMm,
    segments: &[PathSegment],
    tolerance_mm: f64,
) -> Vec<PointMm> {
    let mut points = vec![start];
    let mut current = start;
    for segment in segments {
        match *segment {
            PathSegment::Line { end } => {
                if !points_close(current, end) {
                    points.push(end);
                }
                current = end;
            }
            PathSegment::Cubic { c1, c2, end } => {
                flatten_cubic(current, c1, c2, end, tolerance_mm, &mut points);
                current = end;
            }
        }
    }
    points
}

/// Área firmada de un anillo cerrado (regla de Gauss). El signo conserva la
/// orientación; no se toma valor absoluto.
pub fn signed_area_mm2(points: &[PointMm]) -> f64 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    let mut previous = points[points.len() - 1];
    for &current in points {
        sum += previous.x * current.y - current.x * previous.y;
        previous = current;
    }
    sum / 2.0
}

/// Rectángulo envolvente `(mínimo, máximo)` de una polilínea.
pub fn bounds_mm(points: &[PointMm]) -> Option<(PointMm, PointMm)> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for point in points {
        if !point.x.is_finite() || !point.y.is_finite() {
            return None;
        }
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    if !min_x.is_finite() {
        return None;
    }
    Some((
        PointMm { x: min_x, y: min_y },
        PointMm { x: max_x, y: max_y },
    ))
}

/// Convierte milímetros a unidades enteras de Clipper2 con validación de
/// rango y de valores finitos.
pub fn mm_to_clipper_units(value_mm: f64) -> Result<i64, VectorError> {
    if !value_mm.is_finite() {
        return Err(VectorError::Geometry(
            "coordenada no finita en la geometría".to_string(),
        ));
    }
    if value_mm.abs() > MAX_ABS_MM {
        return Err(VectorError::Geometry(
            "coordenada fuera del límite geométrico permitido".to_string(),
        ));
    }
    let scaled = (value_mm * CLIPPER_UNITS_PER_MM).round();
    if !scaled.is_finite() || scaled.abs() > i64::MAX as f64 {
        return Err(VectorError::Geometry(
            "desbordamiento al convertir a unidades enteras".to_string(),
        ));
    }
    Ok(scaled as i64)
}

/// Convierte unidades enteras de Clipper2 a milímetros.
pub fn clipper_units_to_mm(units: i64) -> f64 {
    units as f64 / CLIPPER_UNITS_PER_MM
}

/// Convierte un anillo en milímetros a `Path64`, eliminando duplicados
/// consecutivos y la repetición del primer punto al final.
pub fn ring_to_path64(points: &[PointMm]) -> Result<Path64, VectorError> {
    let mut path: Path64 = Vec::with_capacity(points.len());
    for point in points {
        let next = Point64 {
            x: mm_to_clipper_units(point.x)?,
            y: mm_to_clipper_units(point.y)?,
        };
        if path.last() != Some(&next) {
            path.push(next);
        }
    }
    if path.len() >= 2 && path.first() == path.last() {
        path.pop();
    }
    Ok(path)
}

/// Convierte un `Path64` a un anillo en milímetros (sin repetir el inicio).
pub fn path64_to_ring(path: &Path64) -> Vec<PointMm> {
    path.iter()
        .map(|point| PointMm {
            x: clipper_units_to_mm(point.x),
            y: clipper_units_to_mm(point.y),
        })
        .collect()
}

/// Unión de anillos en milímetros usando Clipper2 con la regla de relleno
/// indicada. Se usa para reparar o validar geometría, nunca para fusionar
/// colores distintos.
pub fn union_rings(
    rings: &[Vec<PointMm>],
    fill_rule: FillRule,
) -> Result<Vec<Vec<PointMm>>, VectorError> {
    let mut paths: Paths64 = Vec::with_capacity(rings.len());
    for ring in rings {
        let path = ring_to_path64(ring)?;
        if path.len() >= 3 {
            paths.push(path);
        }
    }
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let result = union_subjects_64(&paths, fill_rule);
    Ok(result.iter().map(path64_to_ring).collect())
}

/// Simplifica un anillo en milímetros con la simplificación de Clipper2 y la
/// tolerancia física indicada.
pub fn simplify_ring_clipper(
    points: &[PointMm],
    tolerance_mm: f64,
) -> Result<Vec<PointMm>, VectorError> {
    let path = ring_to_path64(points)?;
    if path.len() < 4 || !tolerance_mm.is_finite() || tolerance_mm <= 0.0 {
        return Ok(path64_to_ring(&path));
    }
    let epsilon = tolerance_mm * CLIPPER_UNITS_PER_MM;
    let paths = vec![path];
    let simplified = simplify_paths(&paths, epsilon, true);
    Ok(simplified.first().map(path64_to_ring).unwrap_or_default())
}

/// Área absoluta de un anillo calculada con Clipper2 (en mm²).
pub fn ring_area_clipper_mm2(points: &[PointMm]) -> Result<f64, VectorError> {
    let path = ring_to_path64(points)?;
    Ok(area(&path).abs() / (CLIPPER_UNITS_PER_MM * CLIPPER_UNITS_PER_MM))
}

/// Área firmada de un anillo calculada con Clipper2 (en mm²). El signo
/// distingue contornos exteriores de huecos en los resultados de unión.
pub fn ring_signed_area_clipper_mm2(points: &[PointMm]) -> Result<f64, VectorError> {
    let path = ring_to_path64(points)?;
    Ok(area(&path) / (CLIPPER_UNITS_PER_MM * CLIPPER_UNITS_PER_MM))
}

/// Comprueba si un punto está estrictamente dentro de un anillo.
pub fn point_inside_ring(point: PointMm, ring: &[PointMm]) -> Result<bool, VectorError> {
    let target = Point64 {
        x: mm_to_clipper_units(point.x)?,
        y: mm_to_clipper_units(point.y)?,
    };
    let path = ring_to_path64(ring)?;
    Ok(matches!(
        point_in_polygon(target, &path),
        PointInPolygonResult::IsInside
    ))
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;
