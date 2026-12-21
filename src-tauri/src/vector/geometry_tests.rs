use super::*;
use crate::vector::model::PointMm;

fn p(x: f64, y: f64) -> PointMm {
    PointMm::new(x, y)
}

#[test]
fn flatten_cubic_preserves_endpoints_and_refines_with_tolerance() {
    let start = p(0.0, 0.0);
    let c1 = p(1.0, 2.0);
    let c2 = p(3.0, 2.0);
    let end = p(4.0, 0.0);

    let coarse = flatten_segments(start, &[PathSegment::Cubic { c1, c2, end }], 0.25);
    let fine = flatten_segments(start, &[PathSegment::Cubic { c1, c2, end }], 0.01);
    let repeated = flatten_segments(start, &[PathSegment::Cubic { c1, c2, end }], 0.01);

    assert_eq!(coarse.first().copied(), Some(start));
    assert_eq!(coarse.last().copied(), Some(end));
    assert_eq!(fine.first().copied(), Some(start));
    assert_eq!(fine.last().copied(), Some(end));
    assert!(
        fine.len() > coarse.len(),
        "una tolerancia menor añade puntos"
    );
    assert_eq!(fine, repeated, "el aplanado es determinista");
}

#[test]
fn flatten_cubic_degenerate_controls_behave_like_a_line() {
    let start = p(0.0, 0.0);
    let end = p(10.0, 0.0);
    let points = flatten_segments(
        start,
        &[PathSegment::Cubic {
            c1: p(3.0, 0.0),
            c2: p(6.0, 0.0),
            end,
        }],
        0.05,
    );
    assert_eq!(points, vec![start, end]);
}

#[test]
fn flatten_line_skips_zero_length_segments() {
    let start = p(1.0, 1.0);
    let points = flatten_segments(
        start,
        &[
            PathSegment::Line { end: start },
            PathSegment::Line { end: p(2.0, 1.0) },
        ],
        0.05,
    );
    assert_eq!(points, vec![start, p(2.0, 1.0)]);
}

#[test]
fn signed_area_and_bounds_of_a_square() {
    let square = vec![p(0.0, 0.0), p(2.0, 0.0), p(2.0, 2.0), p(0.0, 2.0)];
    let area = signed_area_mm2(&square);
    assert!((area.abs() - 4.0).abs() < 1e-9);
    let reversed: Vec<PointMm> = square.iter().rev().copied().collect();
    assert!((signed_area_mm2(&reversed) + area).abs() < 1e-9);
    let (min, max) = bounds_mm(&square).expect("límites válidos");
    assert_eq!(min, p(0.0, 0.0));
    assert_eq!(max, p(2.0, 2.0));
    assert!(bounds_mm(&[p(f64::NAN, 0.0)]).is_none());
}

#[test]
fn clipper_units_are_validated_and_round_trip() {
    let units = mm_to_clipper_units(12.345678).expect("valor válido");
    assert_eq!(units, 12_345_678);
    assert!((clipper_units_to_mm(units) - 12.345678).abs() < 1e-9);
    assert!(mm_to_clipper_units(f64::NAN).is_err());
    assert!(mm_to_clipper_units(f64::INFINITY).is_err());
    assert!(mm_to_clipper_units(1.0e12).is_err());
}

#[test]
fn ring_to_path64_removes_duplicates_and_closing_point() {
    let ring = vec![
        p(0.0, 0.0),
        p(1.0, 0.0),
        p(1.0, 0.0),
        p(1.0, 1.0),
        p(0.0, 0.0),
    ];
    let path = ring_to_path64(&ring).expect("anillo válido");
    assert_eq!(path.len(), 3);
    let back = path64_to_ring(&path);
    assert_eq!(back.len(), 3);
    assert_eq!(back[0], p(0.0, 0.0));
}

#[test]
fn union_rings_merges_overlaps_and_keeps_disjoint_shapes() {
    let a = vec![p(0.0, 0.0), p(4.0, 0.0), p(4.0, 4.0), p(0.0, 4.0)];
    let b = vec![p(2.0, 0.0), p(6.0, 0.0), p(6.0, 4.0), p(2.0, 4.0)];
    let merged = union_rings(&[a, b], FillRule::NonZero).expect("unión válida");
    assert_eq!(merged.len(), 1);
    let area = ring_area_clipper_mm2(&merged[0]).expect("área válida");
    assert!((area - 24.0).abs() < 1e-3, "área unida: {area}");

    let far = vec![p(20.0, 20.0), p(22.0, 20.0), p(22.0, 22.0), p(20.0, 22.0)];
    let near = vec![p(0.0, 0.0), p(2.0, 0.0), p(2.0, 2.0), p(0.0, 2.0)];
    let disjoint = union_rings(&[near, far], FillRule::NonZero).expect("unión válida");
    assert_eq!(disjoint.len(), 2, "las islas separadas se conservan");
}

#[test]
fn simplify_ring_clipper_reduces_collinear_points_within_tolerance() {
    let square = vec![
        p(0.0, 0.0),
        p(1.0, 0.0),
        p(2.0, 0.0),
        p(3.0, 0.0),
        p(4.0, 0.0),
        p(4.0, 4.0),
        p(0.0, 4.0),
    ];
    let simplified = simplify_ring_clipper(&square, 0.01).expect("simplificación válida");
    assert!(simplified.len() < square.len());
    let area = signed_area_mm2(&simplified).abs();
    assert!((area - 16.0).abs() < 1e-3);
}

#[test]
fn point_inside_ring_detects_interior_and_exterior() {
    let square = vec![p(0.0, 0.0), p(4.0, 0.0), p(4.0, 4.0), p(0.0, 4.0)];
    assert!(point_inside_ring(p(2.0, 2.0), &square).expect("consulta válida"));
    assert!(!point_inside_ring(p(5.0, 2.0), &square).expect("consulta válida"));
}
