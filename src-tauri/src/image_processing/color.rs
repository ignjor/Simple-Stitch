//! Utilidades de color compartidas por el muestreo y la eliminación de fondo.
//!
//! Se usa una distancia euclídea ponderada por canal (aproximación tipo
//! "redmean") normalizada a 0..=255. Es determinista, barata y suficiente para
//! comparar un color de fondo con tolerancia; no requiere dependencias extra.

/// Distancia ponderada entre dos colores RGB, en escala 0..=255.
///
/// Los pesos (2, 4, 3) aproximan la sensibilidad perceptual humana: el verde
/// pesa más que el azul y el rojo queda en un punto intermedio.
pub fn color_distance(left: [u8; 3], right: [u8; 3]) -> f32 {
    let dr = f32::from(left[0]) - f32::from(right[0]);
    let dg = f32::from(left[1]) - f32::from(right[1]);
    let db = f32::from(left[2]) - f32::from(right[2]);
    ((2.0 * dr * dr + 4.0 * dg * dg + 3.0 * db * db) / 9.0).sqrt()
}

/// Convierte una tolerancia de usuario (0..=100) en umbral de distancia 0..=255.
pub fn tolerance_threshold(tolerance: u8) -> f32 {
    (f32::from(tolerance.min(100)) / 100.0) * 255.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_colors_have_zero_distance() {
        assert_eq!(color_distance([10, 200, 30], [10, 200, 30]), 0.0);
    }

    #[test]
    fn distance_is_symmetric_and_bounded() {
        let first = [0, 0, 0];
        let second = [255, 255, 255];
        let forward = color_distance(first, second);
        let backward = color_distance(second, first);
        assert!((forward - backward).abs() < f32::EPSILON);
        assert!((forward - 255.0).abs() < 0.01);
    }

    #[test]
    fn tolerance_maps_to_expected_threshold() {
        assert_eq!(tolerance_threshold(0), 0.0);
        assert!((tolerance_threshold(50) - 127.5).abs() < 0.01);
        assert!((tolerance_threshold(100) - 255.0).abs() < 0.01);
        assert!((tolerance_threshold(150) - 255.0).abs() < 0.01);
    }
}
