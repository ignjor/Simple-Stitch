//! Mapa de etiquetas categórico a resolución completa.
//!
//! Cada píxel visible se asigna a un color exacto de la paleta de
//! procesamiento mediante coincidencia RGB exacta; nunca se usa distancia
//! perceptual ni una nueva cuantización. La transparencia no es un color: los
//! píxeles con alfa 0 y los que quedan por debajo del umbral de alfa son
//! `OUTSIDE`.

use image::RgbaImage;

use crate::vector::error::VectorError;

/// Etiqueta de los píxeles que no pertenecen a ninguna región de color.
pub const OUTSIDE: u32 = u32::MAX;

/// Particularidades de transparencia detectadas al construir el mapa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AlphaReport {
    /// Píxeles con `0 < alfa < 255`.
    pub partial_alpha_pixels: u32,
    /// Píxeles semitransparentes que quedan fuera por el umbral de alfa.
    pub excluded_partial_alpha_pixels: u32,
    /// Píxeles completamente transparentes (`alfa == 0`).
    pub transparent_pixels: u32,
}

/// Mapa de etiquetas de resolución completa con la paleta real asociada.
#[derive(Debug)]
pub struct LabelMap {
    pub width: u32,
    pub height: u32,
    /// Una etiqueta por píxel en orden de filas: índice de color o `OUTSIDE`.
    pub labels: Vec<u32>,
    /// RGB exacto de cada etiqueta de color.
    pub rgb: Vec<[u8; 3]>,
    /// RGBA de la paleta de procesamiento que originó cada etiqueta.
    pub palette_rgba: Vec<[u8; 4]>,
    /// Píxeles visibles asignados a cada etiqueta.
    pub pixel_counts: Vec<u32>,
}

impl LabelMap {
    /// Etiqueta del píxel `(x, y)` o `OUTSIDE` si está fuera del lienzo.
    pub fn label(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return OUTSIDE;
        }
        self.labels[y as usize * self.width as usize + x as usize]
    }
}

/// Construye el mapa de etiquetas exacto desde el resultado procesado.
///
/// `palette` contiene los RGBA exactos de la paleta visible del procesamiento.
/// Los colores de la paleta se deduplican por RGB: una región vectorial se
/// identifica por su color visible, no por su canal alfa.
pub fn build_label_map(
    image: &RgbaImage,
    palette: &[[u8; 4]],
    alpha_threshold: u8,
) -> Result<(LabelMap, AlphaReport), VectorError> {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Err(VectorError::InvalidParameters(
            "la imagen procesada no tiene dimensiones".to_string(),
        ));
    }
    if palette.is_empty() {
        return Err(VectorError::ColorReductionRequired);
    }

    let mut rgb: Vec<[u8; 3]> = Vec::new();
    let mut palette_rgba: Vec<[u8; 4]> = Vec::new();
    for &rgba in palette {
        if rgba[3] == 0 {
            continue;
        }
        let color = [rgba[0], rgba[1], rgba[2]];
        if rgb.contains(&color) {
            continue;
        }
        rgb.push(color);
        palette_rgba.push(rgba);
    }
    if rgb.is_empty() {
        return Err(VectorError::ColorReductionRequired);
    }

    let mut labels = vec![OUTSIDE; width as usize * height as usize];
    let mut pixel_counts = vec![0u32; rgb.len()];
    let mut report = AlphaReport::default();
    let mut visible_pixels = 0u32;

    for (index, pixel) in image.pixels().enumerate() {
        let alpha = pixel[3];
        if alpha == 0 {
            report.transparent_pixels += 1;
            continue;
        }
        if alpha < 255 {
            report.partial_alpha_pixels += 1;
        }
        if alpha < alpha_threshold {
            if alpha < 255 {
                report.excluded_partial_alpha_pixels += 1;
            }
            continue;
        }
        let color = [pixel[0], pixel[1], pixel[2]];
        let Some(label) = rgb.iter().position(|&entry| entry == color) else {
            let x = (index as u32) % width;
            let y = (index as u32) / width;
            return Err(VectorError::UnmappedColor(format!(
                "({x}, {y}) RGB({}, {}, {})",
                color[0], color[1], color[2]
            )));
        };
        labels[index] = label as u32;
        pixel_counts[label] += 1;
        visible_pixels += 1;
    }

    if visible_pixels == 0 {
        return Err(VectorError::InvalidParameters(
            "no hay píxeles visibles para vectorizar".to_string(),
        ));
    }

    Ok((
        LabelMap {
            width,
            height,
            labels,
            rgb,
            palette_rgba,
            pixel_counts,
        },
        report,
    ))
}

/// Cuenta componentes conectados (8-conexión) de una etiqueta concreta.
///
/// Es la misma conectividad que usa el modo mosaico de VTracer para agrupar
/// islas de una región, de modo que el recuento esperado sea comparable con
/// los componentes vectoriales.
pub fn count_connected_components(map: &LabelMap, label: u32) -> u32 {
    let (width, height) = (map.width as i32, map.height as i32);
    let mut visited = vec![false; map.labels.len()];
    let mut components = 0u32;
    let mut stack: Vec<(i32, i32)> = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let index = (y * width + x) as usize;
            if visited[index] || map.labels[index] != label {
                continue;
            }
            components += 1;
            visited[index] = true;
            stack.push((x, y));
            while let Some((cx, cy)) = stack.pop() {
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let (nx, ny) = (cx + dx, cy + dy);
                        if nx < 0 || ny < 0 || nx >= width || ny >= height {
                            continue;
                        }
                        let neighbor = (ny * width + nx) as usize;
                        if visited[neighbor] || map.labels[neighbor] != label {
                            continue;
                        }
                        visited[neighbor] = true;
                        stack.push((nx, ny));
                    }
                }
            }
        }
    }
    components
}

/// Cuenta huecos interiores de una etiqueta: componentes (4-conexión) de
/// píxeles que no son de esa etiqueta y que no alcanzan el borde del lienzo.
pub fn count_enclosed_holes(map: &LabelMap, label: u32) -> u32 {
    let (width, height) = (map.width as i32, map.height as i32);
    let mut visited = vec![false; map.labels.len()];
    let mut stack: Vec<(i32, i32)> = Vec::new();

    // Marca todo el fondo exterior alcanzable desde el borde.
    for y in 0..height {
        for x in 0..width {
            if x != 0 && y != 0 && x != width - 1 && y != height - 1 {
                continue;
            }
            let index = (y * width + x) as usize;
            if visited[index] || map.labels[index] == label {
                continue;
            }
            visited[index] = true;
            stack.push((x, y));
            while let Some((cx, cy)) = stack.pop() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < 0 || ny < 0 || nx >= width || ny >= height {
                        continue;
                    }
                    let neighbor = (ny * width + nx) as usize;
                    if visited[neighbor] || map.labels[neighbor] == label {
                        continue;
                    }
                    visited[neighbor] = true;
                    stack.push((nx, ny));
                }
            }
        }
    }

    // Cualquier píxel no visitado que no sea de la etiqueta forma un hueco.
    let mut holes = 0u32;
    for y in 0..height {
        for x in 0..width {
            let index = (y * width + x) as usize;
            if visited[index] || map.labels[index] == label {
                continue;
            }
            holes += 1;
            visited[index] = true;
            stack.push((x, y));
            while let Some((cx, cy)) = stack.pop() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < 0 || ny < 0 || nx >= width || ny >= height {
                        continue;
                    }
                    let neighbor = (ny * width + nx) as usize;
                    if visited[neighbor] || map.labels[neighbor] == label {
                        continue;
                    }
                    visited[neighbor] = true;
                    stack.push((nx, ny));
                }
            }
        }
    }
    holes
}

#[cfg(test)]
#[path = "label_map_tests.rs"]
mod tests;
