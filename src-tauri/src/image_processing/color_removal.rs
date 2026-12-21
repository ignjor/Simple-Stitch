//! Operaciones semánticas de color dentro de un polígono: eliminación de uno o
//! varios colores de la paleta y unión dirigida de un color en otro.
//!
//! Estas operaciones actúan sobre el resultado ya cuantizado, no sobre la
//! máscara previa a la cuantización. Cada operación se guarda de forma
//! semántica y compacta: el polígono normalizado del lazo y las identidades
//! RGBA exactas implicadas. No se guardan copias de la imagen ni se aproxima
//! ningún color con tolerancias.
//!
//! El polígono se evalúa con regla par-impar sobre coordenadas de imagen y con
//! los bordes incluidos: un píxel cuyo centro cae exactamente sobre un lado
//! del polígono se considera dentro. El recorrido se limita al rectángulo
//! envolvente del polígono.

use image::{Rgba, RgbaImage};

use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::mask::validate_normalized_point;

const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

/// Operación semántica de eliminación local de uno o varios colores.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorDeletionOperation {
    /// Polígono del lazo en coordenadas normalizadas 0..=1.
    pub polygon: Vec<(f32, f32)>,
    /// Identidades RGBA exactas de los colores seleccionados en la paleta.
    pub colors: Vec<[u8; 4]>,
}

/// Operación semántica de unión dirigida: reemplaza un color exacto por otro.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorMergeOperation {
    /// Polígono del lazo en coordenadas normalizadas 0..=1.
    pub polygon: Vec<(f32, f32)>,
    /// Color exacto cuyos píxeles serán reemplazados.
    pub source: [u8; 4],
    /// Color exacto que recibirán esos píxeles.
    pub target: [u8; 4],
}

/// Operación semántica de color aplicada sobre el resultado cuantizado.
#[derive(Debug, Clone, PartialEq)]
pub enum ColorOperation {
    Deletion(ColorDeletionOperation),
    Merge(ColorMergeOperation),
}

fn validate_polygon(polygon: &[(f32, f32)]) -> Result<(), ImageProcessingError> {
    if polygon.len() < 3 {
        return Err(ImageProcessingError::InvalidEdit(
            "el lazo debe contener al menos tres puntos".to_string(),
        ));
    }
    for &(x, y) in polygon {
        validate_normalized_point(x, y)?;
    }
    Ok(())
}

/// Valida un polígono de lazo y los colores seleccionados.
pub fn validate_color_deletion(
    polygon: &[(f32, f32)],
    colors: &[[u8; 4]],
) -> Result<(), ImageProcessingError> {
    validate_polygon(polygon)?;
    if colors.is_empty() {
        return Err(ImageProcessingError::InvalidEdit(
            "selecciona al menos un color de la paleta".to_string(),
        ));
    }
    if colors.iter().any(|color| color[3] == 0) {
        return Err(ImageProcessingError::InvalidEdit(
            "el color seleccionado no es visible en la paleta".to_string(),
        ));
    }
    Ok(())
}

/// Valida un polígono de lazo y los colores de origen y destino de una unión.
pub fn validate_color_merge(
    polygon: &[(f32, f32)],
    source: [u8; 4],
    target: [u8; 4],
) -> Result<(), ImageProcessingError> {
    validate_polygon(polygon)?;
    if source[3] == 0 {
        return Err(ImageProcessingError::InvalidEdit(
            "el color de origen no es visible en la paleta".to_string(),
        ));
    }
    if target[3] == 0 {
        return Err(ImageProcessingError::InvalidEdit(
            "el color de destino no es visible en la paleta".to_string(),
        ));
    }
    if source == target {
        return Err(ImageProcessingError::InvalidEdit(
            "el color de origen y el de destino deben ser distintos".to_string(),
        ));
    }
    Ok(())
}

/// Valida cualquier operación semántica de color.
pub fn validate_color_operation(operation: &ColorOperation) -> Result<(), ImageProcessingError> {
    match operation {
        ColorOperation::Deletion(deletion) => {
            validate_color_deletion(&deletion.polygon, &deletion.colors)
        }
        ColorOperation::Merge(merge) => {
            validate_color_merge(&merge.polygon, merge.source, merge.target)
        }
    }
}

/// Elimina los píxeles que coinciden exactamente con cualquiera de los colores
/// indicados dentro del polígono. Devuelve cuántos píxeles pasaron a
/// transparente.
pub fn apply_color_deletion(
    image: &mut RgbaImage,
    operation: &ColorDeletionOperation,
) -> Result<u32, ImageProcessingError> {
    validate_color_deletion(&operation.polygon, &operation.colors)?;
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
            let current = *image.get_pixel(x, y);
            let rgba = [current[0], current[1], current[2], current[3]];
            if rgba[3] == 0 || !operation.colors.contains(&rgba) {
                continue;
            }
            image.put_pixel(x, y, Rgba(TRANSPARENT));
            removed += 1;
        }
    }
    Ok(removed)
}

/// Reemplaza el color de origen por el color de destino exacto en los píxeles
/// visibles que lo igualan dentro del polígono. Devuelve cuántos píxeles se
/// convirtieron.
pub fn apply_color_merge(
    image: &mut RgbaImage,
    operation: &ColorMergeOperation,
) -> Result<u32, ImageProcessingError> {
    validate_color_merge(&operation.polygon, operation.source, operation.target)?;
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Ok(0);
    }
    let polygon = to_pixel_polygon(&operation.polygon, width, height);
    let Some((start_x, end_x, start_y, end_y)) = polygon_pixel_bounds(&polygon, width, height)
    else {
        return Ok(0);
    };

    let mut converted = 0;
    for y in start_y..=end_y {
        for x in start_x..=end_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            if !point_in_polygon(&polygon, px, py) {
                continue;
            }
            let current = *image.get_pixel(x, y);
            let rgba = [current[0], current[1], current[2], current[3]];
            if rgba[3] == 0 || rgba != operation.source {
                continue;
            }
            image.put_pixel(x, y, Rgba(operation.target));
            converted += 1;
        }
    }
    Ok(converted)
}

/// Aplica operaciones de color en orden cronológico sobre una copia del
/// resultado cuantizado.
///
/// Una unión solo se aplica si los colores exactos de origen y destino existen
/// en la paleta base; así nunca se introduce un color ajeno a la paleta ni se
/// aproxima una conversión. Si alguno falta, la operación se omite sin perder
/// su registro para futuros reprocesados.
pub fn apply_color_operations(
    image: &mut RgbaImage,
    base_palette: &[[u8; 4]],
    operations: &[ColorOperation],
) -> Result<u32, ImageProcessingError> {
    for operation in operations {
        validate_color_operation(operation)?;
    }
    let mut total = 0;
    for operation in operations {
        match operation {
            ColorOperation::Deletion(deletion) => {
                total += apply_color_deletion(image, deletion)?;
            }
            ColorOperation::Merge(merge) => {
                if base_palette.contains(&merge.source) && base_palette.contains(&merge.target) {
                    total += apply_color_merge(image, merge)?;
                }
            }
        }
    }
    Ok(total)
}

enum PreparedColorKind {
    Deletion(Vec<[u8; 4]>),
    Merge { source: [u8; 4], target: [u8; 4] },
}

struct PreparedColorOperation {
    polygon: Vec<(f32, f32)>,
    bounds: Option<(u32, u32, u32, u32)>,
    kind: PreparedColorKind,
}

impl PreparedColorOperation {
    fn contains_pixel(&self, x: u32, y: u32, px: f32, py: f32) -> bool {
        let Some((start_x, end_x, start_y, end_y)) = self.bounds else {
            return false;
        };
        if x < start_x || x > end_x || y < start_y || y > end_y {
            return false;
        }
        point_in_polygon(&self.polygon, px, py)
    }
}

fn prepare_color_operations(
    base_palette: &[[u8; 4]],
    operations: &[ColorOperation],
    width: u32,
    height: u32,
) -> Vec<PreparedColorOperation> {
    let mut prepared = Vec::new();
    for operation in operations {
        match operation {
            ColorOperation::Deletion(deletion) => {
                if validate_color_deletion(&deletion.polygon, &deletion.colors).is_err() {
                    continue;
                }
                let polygon = to_pixel_polygon(&deletion.polygon, width, height);
                let bounds = polygon_pixel_bounds(&polygon, width, height);
                prepared.push(PreparedColorOperation {
                    polygon,
                    bounds,
                    kind: PreparedColorKind::Deletion(deletion.colors.clone()),
                });
            }
            ColorOperation::Merge(merge) => {
                if !base_palette.contains(&merge.source) || !base_palette.contains(&merge.target) {
                    continue;
                }
                if validate_color_merge(&merge.polygon, merge.source, merge.target).is_err() {
                    continue;
                }
                let polygon = to_pixel_polygon(&merge.polygon, width, height);
                let bounds = polygon_pixel_bounds(&polygon, width, height);
                prepared.push(PreparedColorOperation {
                    polygon,
                    bounds,
                    kind: PreparedColorKind::Merge {
                        source: merge.source,
                        target: merge.target,
                    },
                });
            }
        }
    }
    prepared
}

fn effective_color(
    base: [u8; 4],
    x: u32,
    y: u32,
    px: f32,
    py: f32,
    operations: &[PreparedColorOperation],
) -> [u8; 4] {
    let mut rgba = base;
    if rgba[3] == 0 {
        return rgba;
    }
    for operation in operations {
        if !operation.contains_pixel(x, y, px, py) {
            continue;
        }
        match &operation.kind {
            PreparedColorKind::Deletion(colors) => {
                if colors.contains(&rgba) {
                    return TRANSPARENT;
                }
            }
            PreparedColorKind::Merge { source, target } => {
                if rgba == *source {
                    rgba = *target;
                }
            }
        }
    }
    rgba
}

/// Cuenta cuántos píxeles afectaría una operación nueva sobre la imagen
/// cuantizada base teniendo en cuenta las operaciones ya activas, sin
/// modificar la imagen ni clonar el buffer completo.
///
/// Para una unión se exige que los colores exactos de origen y destino existan
/// en la paleta base, igual que al aplicarla. El recuento simula las
/// operaciones activas en orden cronológico sobre cada píxel candidato.
pub fn count_new_color_operation(
    image: &RgbaImage,
    base_palette: &[[u8; 4]],
    existing_operations: &[ColorOperation],
    new_operation: &ColorOperation,
) -> Result<u32, ImageProcessingError> {
    validate_color_operation(new_operation)?;
    if let ColorOperation::Merge(merge) = new_operation
        && (!base_palette.contains(&merge.source) || !base_palette.contains(&merge.target))
    {
        return Ok(0);
    }
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Ok(0);
    }
    let new_polygon = match new_operation {
        ColorOperation::Deletion(deletion) => &deletion.polygon,
        ColorOperation::Merge(merge) => &merge.polygon,
    };
    let pixel_polygon = to_pixel_polygon(new_polygon, width, height);
    let Some((start_x, end_x, start_y, end_y)) =
        polygon_pixel_bounds(&pixel_polygon, width, height)
    else {
        return Ok(0);
    };
    let prepared = prepare_color_operations(base_palette, existing_operations, width, height);

    let mut matched = 0;
    for y in start_y..=end_y {
        for x in start_x..=end_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            if !point_in_polygon(&pixel_polygon, px, py) {
                continue;
            }
            let base_pixel = image.get_pixel(x, y);
            let base_rgba = [base_pixel[0], base_pixel[1], base_pixel[2], base_pixel[3]];
            if base_rgba[3] == 0 {
                continue;
            }
            let current = effective_color(base_rgba, x, y, px, py, &prepared);
            if current[3] == 0 {
                continue;
            }
            let affects = match new_operation {
                ColorOperation::Deletion(deletion) => deletion.colors.contains(&current),
                ColorOperation::Merge(merge) => current == merge.source,
            };
            if affects {
                matched += 1;
            }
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
#[path = "color_removal_tests.rs"]
mod tests;
