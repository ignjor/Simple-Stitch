//! Historial de ediciones y rasterización de trazos sobre la máscara.
//!
//! El historial almacena operaciones compactas: deltas de píxeles para las
//! ediciones de máscara (`PixelChange`) y operaciones semánticas (polígono y
//! color exacto) para las eliminaciones locales de color de la paleta. Nunca
//! guarda copias de la imagen RGBA ni de la máscara completa. Undo y rehacer
//! aplican o revierten las operaciones en orden cronológico determinista; una
//! operación nueva después de deshacer descarta la rama de rehacer.

use serde::{Deserialize, Serialize};

use crate::image_processing::color_removal::{
    ColorDeletionOperation, ColorMergeOperation, ColorOperation,
};
use crate::image_processing::error::ImageProcessingError;
use crate::image_processing::mask::{
    CorrectionMask, EDIT_ERASE, EDIT_RESTORE, validate_normalized_point,
};

/// Tamaño máximo del pincel en píxeles de la imagen original.
pub const MAX_BRUSH_SIZE: u32 = 256;

/// Herramienta manual de edición.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StrokeTool {
    Erase,
    Restore,
}

/// Cambio de estado de un píxel dentro de la máscara.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelChange {
    pub index: u32,
    pub before: u8,
    pub after: u8,
}

/// Operación reversible del historial cronológico.
#[derive(Debug, Clone, PartialEq)]
pub enum EditOperation {
    Mask { changes: Vec<PixelChange> },
    ColorDeletion(ColorDeletionOperation),
    ColorMerge(ColorMergeOperation),
}

/// Resultado de deshacer o rehacer un paso del historial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryStep {
    /// Cambió la máscara; indica cuántos píxeles se restauraron o reaplicaron.
    Mask { changed_pixels: u32 },
    /// Cambió la lista de operaciones de color (eliminación o unión); el
    /// resultado se recalcula al volver a procesar la imagen.
    Color,
}

/// Pila de deshacer/rehacer compartida por máscara y eliminaciones de color.
#[derive(Debug, Default)]
pub struct EditHistory {
    operations: Vec<EditOperation>,
    cursor: usize,
}

impl EditHistory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }

    pub fn can_redo(&self) -> bool {
        self.cursor < self.operations.len()
    }

    /// Registra una operación de máscara nueva. Los cambios vacíos se ignoran
    /// para que un trazo sin efecto no ocupe un paso del historial.
    pub fn record(&mut self, changes: Vec<PixelChange>) {
        if changes.is_empty() {
            return;
        }
        self.push_operation(EditOperation::Mask { changes });
    }

    /// Registra una operación de color (eliminación múltiple o unión) como un
    /// único paso atómico. Debe llamarse solo si produjo coincidencias, para no
    /// añadir pasos vacíos.
    pub fn record_color_operation(&mut self, operation: ColorOperation) {
        self.push_operation(match operation {
            ColorOperation::Deletion(deletion) => EditOperation::ColorDeletion(deletion),
            ColorOperation::Merge(merge) => EditOperation::ColorMerge(merge),
        });
    }

    fn push_operation(&mut self, operation: EditOperation) {
        self.operations.truncate(self.cursor);
        self.operations.push(operation);
        self.cursor = self.operations.len();
    }

    /// Operaciones de color activas en su orden cronológico.
    pub fn color_operations(&self) -> Vec<ColorOperation> {
        self.operations[..self.cursor]
            .iter()
            .filter_map(|operation| match operation {
                EditOperation::ColorDeletion(deletion) => {
                    Some(ColorOperation::Deletion(deletion.clone()))
                }
                EditOperation::ColorMerge(merge) => Some(ColorOperation::Merge(merge.clone())),
                EditOperation::Mask { .. } => None,
            })
            .collect()
    }

    /// Deshace la última operación aplicada. Las operaciones de máscara
    /// restauran sus deltas; las de color simplemente salen de la lista activa.
    pub fn undo(&mut self, mask: &mut CorrectionMask) -> Option<HistoryStep> {
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        match &self.operations[self.cursor] {
            EditOperation::Mask { changes } => {
                for change in changes.iter().rev() {
                    mask.set_state_at_index(change.index as usize, change.before);
                }
                Some(HistoryStep::Mask {
                    changed_pixels: changes.len() as u32,
                })
            }
            EditOperation::ColorDeletion(_) | EditOperation::ColorMerge(_) => {
                Some(HistoryStep::Color)
            }
        }
    }

    /// Rehace la siguiente operación descartada por un deshacer.
    pub fn redo(&mut self, mask: &mut CorrectionMask) -> Option<HistoryStep> {
        if self.cursor >= self.operations.len() {
            return None;
        }
        let operation = &self.operations[self.cursor];
        let step = match operation {
            EditOperation::Mask { changes } => {
                for change in changes {
                    mask.set_state_at_index(change.index as usize, change.after);
                }
                HistoryStep::Mask {
                    changed_pixels: changes.len() as u32,
                }
            }
            EditOperation::ColorDeletion(_) | EditOperation::ColorMerge(_) => HistoryStep::Color,
        };
        self.cursor += 1;
        Some(step)
    }
}

/// Resultado de una operación de edición sobre la máscara.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditOutcome {
    pub changed_pixels: u32,
    pub can_undo: bool,
    pub can_redo: bool,
}

/// Asigna `target` a los índices indicados y devuelve solo los píxeles que
/// cambiaron de estado. Los índices repetidos no generan cambios duplicados.
pub fn apply_state_to_indices(
    mask: &mut CorrectionMask,
    indices: &[u32],
    target: u8,
) -> Vec<PixelChange> {
    let mut changes = Vec::new();
    for &index in indices {
        let index_usize = index as usize;
        let before = mask.state_at_index(index_usize);
        if before == target {
            continue;
        }
        mask.set_state_at_index(index_usize, target);
        changes.push(PixelChange {
            index,
            before,
            after: target,
        });
    }
    changes
}

/// Rasteriza un trazo de pincel circular sobre la máscara.
///
/// Los puntos llegan en coordenadas normalizadas 0..=1; `brush_size` es el
/// diámetro en píxeles de la imagen original. Se unen los puntos consecutivos
/// con segmentos y se pinta todo píxel cuyo centro quede a distancia menor o
/// igual que el radio. El resultado es determinista: mismo trazo, mismos
/// cambios y en el mismo orden.
pub fn apply_stroke(
    mask: &mut CorrectionMask,
    tool: StrokeTool,
    brush_size: u32,
    points: &[(f32, f32)],
) -> Result<Vec<PixelChange>, ImageProcessingError> {
    if points.is_empty() {
        return Err(ImageProcessingError::InvalidEdit(
            "el trazo no contiene puntos".to_string(),
        ));
    }
    if !(1..=MAX_BRUSH_SIZE).contains(&brush_size) {
        return Err(ImageProcessingError::InvalidEdit(format!(
            "el tamaño del pincel debe estar entre 1 y {MAX_BRUSH_SIZE} píxeles"
        )));
    }
    for &(x, y) in points {
        validate_normalized_point(x, y)?;
    }

    let (width, height) = mask.dimensions();
    if width == 0 || height == 0 {
        return Ok(Vec::new());
    }

    let target = match tool {
        StrokeTool::Erase => EDIT_ERASE,
        StrokeTool::Restore => EDIT_RESTORE,
    };
    let radius = brush_size as f32 / 2.0;
    let pixel_points: Vec<(f32, f32)> = points
        .iter()
        .map(|&(x, y)| (x * width as f32, y * height as f32))
        .collect();

    let mut changes = Vec::new();
    if pixel_points.len() == 1 {
        let (cx, cy) = pixel_points[0];
        paint_disc(
            mask,
            width,
            height,
            cx,
            cy,
            cx,
            cy,
            radius,
            target,
            &mut changes,
        );
    } else {
        for pair in pixel_points.windows(2) {
            let (ax, ay) = pair[0];
            let (bx, by) = pair[1];
            paint_disc(
                mask,
                width,
                height,
                ax,
                ay,
                bx,
                by,
                radius,
                target,
                &mut changes,
            );
        }
    }
    Ok(changes)
}

#[allow(clippy::too_many_arguments)]
fn paint_disc(
    mask: &mut CorrectionMask,
    width: u32,
    height: u32,
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    radius: f32,
    target: u8,
    changes: &mut Vec<PixelChange>,
) {
    let min_x = ax.min(bx) - radius - 1.0;
    let max_x = ax.max(bx) + radius + 1.0;
    let min_y = ay.min(by) - radius - 1.0;
    let max_y = ay.max(by) + radius + 1.0;

    let start_x = (min_x.floor() as i32).clamp(0, width as i32 - 1);
    let end_x = (max_x.ceil() as i32).clamp(0, width as i32 - 1);
    let start_y = (min_y.floor() as i32).clamp(0, height as i32 - 1);
    let end_y = (max_y.ceil() as i32).clamp(0, height as i32 - 1);

    for y in start_y..=end_y {
        for x in start_x..=end_x {
            let center_x = x as f32 + 0.5;
            let center_y = y as f32 + 0.5;
            if distance_to_segment(center_x, center_y, ax, ay, bx, by) > radius {
                continue;
            }
            let index = (y as usize) * (width as usize) + x as usize;
            let before = mask.state_at_index(index);
            if before == target {
                continue;
            }
            mask.set_state_at_index(index, target);
            changes.push(PixelChange {
                index: index as u32,
                before,
                after: target,
            });
        }
    }
}

fn distance_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let length_squared = abx * abx + aby * aby;
    if length_squared <= f32::EPSILON {
        return ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
    }
    let t = (((px - ax) * abx + (py - ay) * aby) / length_squared).clamp(0.0, 1.0);
    let closest_x = ax + t * abx;
    let closest_y = ay + t * aby;
    ((px - closest_x).powi(2) + (py - closest_y).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image_processing::color_removal::{
        ColorDeletionOperation, ColorMergeOperation, ColorOperation,
    };
    use crate::image_processing::mask::{EDIT_ERASE, EDIT_NONE, EDIT_RESTORE};

    fn center_of(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
        (
            (x as f32 + 0.5) / width as f32,
            (y as f32 + 0.5) / height as f32,
        )
    }

    #[test]
    fn single_point_paints_a_round_pixel_disc() {
        let mut mask = CorrectionMask::new(9, 9);
        let point = center_of(4, 4, 9, 9);
        let changes =
            apply_stroke(&mut mask, StrokeTool::Erase, 3, &[point]).expect("trazo válido");
        assert_eq!(changes.len(), 9);
        assert_eq!(mask.state_at(4, 4), EDIT_ERASE);
        assert_eq!(mask.state_at(4, 3), EDIT_ERASE);
        assert_eq!(mask.state_at(4, 2), EDIT_NONE);
        assert_eq!(mask.state_at(1, 4), EDIT_NONE);
    }

    #[test]
    fn consecutive_points_fill_the_gap_without_missing_pixels() {
        let mut mask = CorrectionMask::new(16, 5);
        let start = center_of(2, 2, 16, 5);
        let end = center_of(12, 2, 16, 5);
        apply_stroke(&mut mask, StrokeTool::Erase, 3, &[start, end]).expect("trazo válido");
        for x in 2..=12 {
            assert_eq!(mask.state_at(x, 2), EDIT_ERASE, "falta x={x}");
        }
        assert_eq!(mask.state_at(2, 1), EDIT_ERASE);
        assert_eq!(mask.state_at(2, 0), EDIT_NONE);
    }

    #[test]
    fn erase_and_restore_use_their_own_state() {
        let mut mask = CorrectionMask::new(10, 10);
        let point = center_of(5, 5, 10, 10);
        apply_stroke(&mut mask, StrokeTool::Erase, 4, &[point]).expect("trazo válido");
        assert_eq!(mask.state_at(5, 5), EDIT_ERASE);

        let restore_changes =
            apply_stroke(&mut mask, StrokeTool::Restore, 4, &[point]).expect("trazo válido");
        assert!(!restore_changes.is_empty());
        assert_eq!(mask.state_at(5, 5), EDIT_RESTORE);
        // Repetir el mismo trazo no genera cambios nuevos ni duplicados.
        let again =
            apply_stroke(&mut mask, StrokeTool::Restore, 4, &[point]).expect("trazo válido");
        assert!(again.is_empty());
    }

    #[test]
    fn history_undoes_and_redoes_operations_and_discards_redo_branch() {
        let mut mask = CorrectionMask::new(4, 1);
        let mut history = EditHistory::new();
        assert!(!history.can_undo());
        assert!(!history.can_redo());

        let first = apply_state_to_indices(&mut mask, &[0, 1], EDIT_ERASE);
        history.record(first);
        let second = apply_state_to_indices(&mut mask, &[1, 2], EDIT_RESTORE);
        history.record(second);
        assert!(history.can_undo());
        assert!(!history.can_redo());
        assert_eq!(mask.state_at(1, 0), EDIT_RESTORE);
        assert_eq!(mask.state_at(2, 0), EDIT_RESTORE);

        assert_eq!(
            history.undo(&mut mask),
            Some(HistoryStep::Mask { changed_pixels: 2 })
        );
        assert_eq!(mask.state_at(1, 0), EDIT_ERASE);
        assert_eq!(mask.state_at(2, 0), EDIT_NONE);
        assert!(history.can_redo());

        assert_eq!(
            history.redo(&mut mask),
            Some(HistoryStep::Mask { changed_pixels: 2 })
        );
        assert_eq!(mask.state_at(1, 0), EDIT_RESTORE);
        assert_eq!(mask.state_at(2, 0), EDIT_RESTORE);

        history.undo(&mut mask);
        let replacement = apply_state_to_indices(&mut mask, &[3], EDIT_ERASE);
        history.record(replacement);
        assert!(!history.can_redo());
        assert_eq!(mask.state_at(3, 0), EDIT_ERASE);
    }

    #[test]
    fn color_deletions_share_chronological_history_with_mask_operations() {
        let mut mask = CorrectionMask::new(4, 1);
        let mut history = EditHistory::new();
        let deletion = ColorDeletionOperation {
            polygon: vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            colors: vec![[10, 20, 30, 255], [40, 50, 60, 255]],
        };
        let operation = ColorOperation::Deletion(deletion.clone());

        history.record(apply_state_to_indices(&mut mask, &[0], EDIT_ERASE));
        history.record_color_operation(operation.clone());
        assert_eq!(history.color_operations(), vec![operation.clone()]);

        assert_eq!(history.undo(&mut mask), Some(HistoryStep::Color));
        assert!(history.color_operations().is_empty());
        assert_eq!(mask.state_at(0, 0), EDIT_ERASE);
        assert!(history.can_redo());

        assert_eq!(
            history.undo(&mut mask),
            Some(HistoryStep::Mask { changed_pixels: 1 })
        );
        assert_eq!(mask.state_at(0, 0), EDIT_NONE);
        assert!(!history.can_undo());

        assert_eq!(
            history.redo(&mut mask),
            Some(HistoryStep::Mask { changed_pixels: 1 })
        );
        assert_eq!(history.redo(&mut mask), Some(HistoryStep::Color));
        assert_eq!(history.color_operations(), vec![operation]);
        assert!(!history.can_redo());
    }

    #[test]
    fn color_merge_is_an_atomic_history_step_among_other_operations() {
        let mut mask = CorrectionMask::new(4, 1);
        let mut history = EditHistory::new();
        let merge = ColorMergeOperation {
            polygon: vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            source: [10, 20, 30, 255],
            target: [40, 50, 60, 255],
        };
        let merge_operation = ColorOperation::Merge(merge.clone());

        history.record(apply_state_to_indices(&mut mask, &[3], EDIT_RESTORE));
        history.record_color_operation(merge_operation.clone());
        assert_eq!(history.color_operations(), vec![merge_operation]);

        assert_eq!(history.undo(&mut mask), Some(HistoryStep::Color));
        assert!(history.color_operations().is_empty());
        assert_eq!(
            history.undo(&mut mask),
            Some(HistoryStep::Mask { changed_pixels: 1 })
        );
        assert_eq!(mask.state_at(3, 0), EDIT_NONE);

        history.redo(&mut mask);
        assert_eq!(history.redo(&mut mask), Some(HistoryStep::Color));
        assert_eq!(
            history.color_operations(),
            vec![ColorOperation::Merge(merge)]
        );
        assert!(history.can_undo());
        assert!(!history.can_redo());
    }

    #[test]
    fn empty_operations_are_not_recorded() {
        let mut history = EditHistory::new();
        history.record(Vec::new());
        assert!(!history.can_undo());
    }

    #[test]
    fn stroke_validation_rejects_invalid_input() {
        let mut mask = CorrectionMask::new(4, 4);
        assert!(apply_stroke(&mut mask, StrokeTool::Erase, 2, &[]).is_err());
        assert!(apply_stroke(&mut mask, StrokeTool::Erase, 0, &[(0.5, 0.5)]).is_err());
        assert!(apply_stroke(&mut mask, StrokeTool::Erase, 300, &[(0.5, 0.5)]).is_err());
        assert!(apply_stroke(&mut mask, StrokeTool::Erase, 2, &[(0.5, 1.5)]).is_err());
        assert!(apply_stroke(&mut mask, StrokeTool::Erase, 2, &[(f32::NAN, 0.5)]).is_err());
    }

    #[test]
    fn stroke_rasterization_is_deterministic() {
        let points = [center_of(1, 1, 12, 12), center_of(9, 7, 12, 12)];
        let mut first_mask = CorrectionMask::new(12, 12);
        let mut second_mask = CorrectionMask::new(12, 12);
        let first =
            apply_stroke(&mut first_mask, StrokeTool::Erase, 3, &points).expect("trazo válido");
        let second =
            apply_stroke(&mut second_mask, StrokeTool::Erase, 3, &points).expect("trazo válido");
        assert_eq!(first, second);
        assert_eq!(first_mask, second_mask);
    }
}
