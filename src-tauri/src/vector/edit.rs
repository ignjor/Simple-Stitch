//! Edición vectorial atómica e historial propio del documento.
//!
//! Cada operación valida la edición, actualiza el modelo, recalcula la
//! geometría derivada y registra un delta semántico para deshacer o rehacer.
//! El historial vectorial es independiente del historial raster de
//! Procesamiento.

use serde::{Deserialize, Serialize};

use crate::vector::document::{
    MIN_SEGMENT_LENGTH_MM, rebuild_document, region_id_for_color, remove_component_uses,
};
use crate::vector::error::VectorError;
use crate::vector::label_map::LabelMap;
use crate::vector::model::{
    BoundaryGeometry, NodeType, PointMm, VectorBoundary, VectorComponent, VectorDocument,
    VectorNode,
};

/// Lado de un límite cúbico sobre el que actúa una edición de control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ControlSide {
    Start,
    End,
}

/// Operaciones vectoriales que el usuario puede aplicar y deshacer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum VectorEditOperation {
    DeleteComponent {
        component_id: String,
    },
    AssignColor {
        component_id: String,
        color_id: String,
    },
    MoveNode {
        node_id: String,
        x_mm: f64,
        y_mm: f64,
    },
    MoveControl {
        boundary_id: String,
        side: ControlSide,
        x_mm: f64,
        y_mm: f64,
    },
    SetNodeType {
        node_id: String,
        node_type: NodeType,
    },
}

/// Instantánea mínima de un componente eliminado para poder restaurarlo.
#[derive(Debug, Clone)]
pub struct DeletedComponentSnapshot {
    pub component: VectorComponent,
    pub component_index: usize,
    pub boundaries: Vec<VectorBoundary>,
    pub nodes: Vec<VectorNode>,
}

/// Control Bézier con su posición previa.
#[derive(Debug, Clone)]
pub struct ControlChange {
    pub boundary_id: String,
    pub side: ControlSide,
    pub previous: PointMm,
}

/// Datos necesarios para invertir una operación confirmada.
#[derive(Debug, Clone)]
pub enum EditInverse {
    DeleteComponent(DeletedComponentSnapshot),
    AssignColor {
        component_id: String,
        previous_color_id: String,
    },
    MoveNode {
        node_id: String,
        previous_x_mm: f64,
        previous_y_mm: f64,
        controls: Vec<ControlChange>,
    },
    MoveControl(ControlChange),
    SetNodeType {
        node_id: String,
        previous_node_type: NodeType,
        controls: Vec<ControlChange>,
    },
}

/// Entrada del historial vectorial.
#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub operation: VectorEditOperation,
    pub inverse: EditInverse,
}

/// Historial propio del documento vectorial (deshacer / rehacer).
#[derive(Debug, Default)]
pub struct VectorHistory {
    undo_stack: Vec<HistoryEntry>,
    redo_stack: Vec<HistoryEntry>,
}

impl VectorHistory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    fn push(&mut self, entry: HistoryEntry) {
        self.undo_stack.push(entry);
        self.redo_stack.clear();
    }
}

fn component_index(doc: &VectorDocument, component_id: &str) -> Result<usize, VectorError> {
    doc.components
        .iter()
        .position(|component| component.id == component_id)
        .ok_or_else(|| VectorError::InvalidEdit(format!("el componente {component_id} no existe")))
}

fn node_index(doc: &VectorDocument, node_id: &str) -> Result<usize, VectorError> {
    doc.nodes
        .iter()
        .position(|node| node.id == node_id)
        .ok_or_else(|| VectorError::InvalidEdit(format!("el nodo {node_id} no existe")))
}

fn boundary_index(doc: &VectorDocument, boundary_id: &str) -> Result<usize, VectorError> {
    doc.boundaries
        .iter()
        .position(|boundary| boundary.id == boundary_id)
        .ok_or_else(|| VectorError::InvalidEdit(format!("el límite {boundary_id} no existe")))
}

fn validate_design_point(
    doc: &VectorDocument,
    point: PointMm,
    label: &str,
) -> Result<(), VectorError> {
    if !point.is_finite() {
        return Err(VectorError::InvalidEdit(format!(
            "{label} no es un punto finito"
        )));
    }
    if !doc.transform.contains_mm(point, 0.0) {
        return Err(VectorError::InvalidEdit(format!(
            "{label} queda fuera del área del diseño"
        )));
    }
    Ok(())
}

/// Los controles Bézier pueden sobresalir del área del diseño (por ejemplo,
/// el ajuste de curvas de VTracer lo hace junto a los bordes), pero deben
/// seguir siendo finitos y quedar dentro de un margen acotado para evitar
/// geometría descontrolada.
fn validate_control_point(
    doc: &VectorDocument,
    point: PointMm,
    label: &str,
) -> Result<(), VectorError> {
    if !point.is_finite() {
        return Err(VectorError::InvalidEdit(format!(
            "{label} no es un punto finito"
        )));
    }
    let margin = doc
        .transform
        .design_width_mm
        .max(doc.transform.design_height_mm);
    let inside = point.x >= -margin
        && point.y >= -margin
        && point.x <= doc.transform.design_width_mm + margin
        && point.y <= doc.transform.design_height_mm + margin;
    if !inside {
        return Err(VectorError::InvalidEdit(format!(
            "{label} queda demasiado lejos del área del diseño"
        )));
    }
    Ok(())
}

fn set_control(
    doc: &mut VectorDocument,
    boundary_index: usize,
    side: ControlSide,
    point: PointMm,
) -> Result<(), VectorError> {
    let Some(boundary) = doc.boundaries.get_mut(boundary_index) else {
        return Err(VectorError::InvalidEdit(
            "el límite indicado no existe".to_string(),
        ));
    };
    let BoundaryGeometry::Cubic { c1, c2 } = &mut boundary.geometry else {
        return Err(VectorError::InvalidEdit(
            "el límite no es una curva Bézier".to_string(),
        ));
    };
    match side {
        ControlSide::Start => *c1 = point,
        ControlSide::End => *c2 = point,
    }
    Ok(())
}

fn apply_operation(
    doc: &mut VectorDocument,
    operation: &VectorEditOperation,
) -> Result<EditInverse, VectorError> {
    match operation {
        VectorEditOperation::DeleteComponent { component_id } => {
            delete_component(doc, component_id)
        }
        VectorEditOperation::AssignColor {
            component_id,
            color_id,
        } => assign_color(doc, component_id, color_id),
        VectorEditOperation::MoveNode {
            node_id,
            x_mm,
            y_mm,
        } => move_node(doc, node_id, PointMm::new(*x_mm, *y_mm)),
        VectorEditOperation::MoveControl {
            boundary_id,
            side,
            x_mm,
            y_mm,
        } => move_control(doc, boundary_id, *side, PointMm::new(*x_mm, *y_mm)),
        VectorEditOperation::SetNodeType { node_id, node_type } => {
            set_node_type(doc, node_id, *node_type)
        }
    }
}

fn delete_component(
    doc: &mut VectorDocument,
    component_id: &str,
) -> Result<EditInverse, VectorError> {
    let index = component_index(doc, component_id)?;
    let component = doc.components[index].clone();
    doc.components.remove(index);
    remove_component_uses(doc, component_id);

    let mut referenced: std::collections::HashSet<String> = std::collections::HashSet::new();
    for other in &doc.components {
        for contour in &other.contours {
            for reference in &contour.boundary_refs {
                referenced.insert(reference.boundary_id.clone());
            }
        }
    }
    let mut removed_boundaries: Vec<VectorBoundary> = Vec::new();
    doc.boundaries.retain(|boundary| {
        let keep = !boundary.uses.is_empty() || referenced.contains(&boundary.id);
        if !keep {
            removed_boundaries.push(boundary.clone());
        }
        keep
    });

    let mut used_nodes: std::collections::HashSet<String> = std::collections::HashSet::new();
    for boundary in &doc.boundaries {
        used_nodes.insert(boundary.start_node_id.clone());
        used_nodes.insert(boundary.end_node_id.clone());
    }
    let mut removed_nodes: Vec<VectorNode> = Vec::new();
    doc.nodes.retain(|node| {
        let keep = used_nodes.contains(&node.id);
        if !keep {
            removed_nodes.push(node.clone());
        }
        keep
    });

    Ok(EditInverse::DeleteComponent(DeletedComponentSnapshot {
        component,
        component_index: index,
        boundaries: removed_boundaries,
        nodes: removed_nodes,
    }))
}

fn assign_color(
    doc: &mut VectorDocument,
    component_id: &str,
    color_id: &str,
) -> Result<EditInverse, VectorError> {
    let index = component_index(doc, component_id)?;
    if !doc.palette.iter().any(|color| color.id == color_id) {
        return Err(VectorError::InvalidEdit(format!(
            "el color {color_id} no existe en la paleta del documento"
        )));
    }
    let previous_color_id = doc.components[index].color_id.clone();
    if previous_color_id == color_id {
        return Err(VectorError::InvalidEdit(
            "el componente ya usa ese color".to_string(),
        ));
    }
    doc.components[index].color_id = color_id.to_string();
    doc.components[index].region_id = region_id_for_color(color_id);
    Ok(EditInverse::AssignColor {
        component_id: component_id.to_string(),
        previous_color_id,
    })
}

fn vector_between(from: PointMm, to: PointMm) -> (f64, f64) {
    (to.x - from.x, to.y - from.y)
}

fn vector_length(vector: (f64, f64)) -> f64 {
    (vector.0 * vector.0 + vector.1 * vector.1).sqrt()
}

fn move_node(
    doc: &mut VectorDocument,
    node_id: &str,
    target: PointMm,
) -> Result<EditInverse, VectorError> {
    let index = node_index(doc, node_id)?;
    validate_design_point(doc, target, "la posición del nodo")?;
    let current = doc.nodes[index].point();
    let delta = PointMm::new(target.x - current.x, target.y - current.y);
    if vector_length(vector_between(current, target)) <= 1e-9 {
        return Err(VectorError::InvalidEdit(
            "el nodo no se ha movido".to_string(),
        ));
    }

    let mut controls: Vec<ControlChange> = Vec::new();
    let mut updates: Vec<(usize, BoundaryGeometry)> = Vec::new();
    for (boundary_i, boundary) in doc.boundaries.iter().enumerate() {
        let touches_start = boundary.start_node_id == node_id;
        let touches_end = boundary.end_node_id == node_id;
        if !touches_start && !touches_end {
            continue;
        }
        let other_id = if touches_start {
            &boundary.end_node_id
        } else {
            &boundary.start_node_id
        };
        let other_point = doc.nodes[node_index(doc, other_id)?].point();
        if vector_length(vector_between(target, other_point)) <= MIN_SEGMENT_LENGTH_MM {
            return Err(VectorError::InvalidEdit(
                "el movimiento dejaría un límite sin longitud".to_string(),
            ));
        }
        let geometry = match &boundary.geometry {
            BoundaryGeometry::Line => BoundaryGeometry::Line,
            BoundaryGeometry::Cubic { c1, c2 } => {
                let mut new_c1 = *c1;
                let mut new_c2 = *c2;
                if touches_start {
                    new_c1 = PointMm::new(c1.x + delta.x, c1.y + delta.y);
                    validate_control_point(doc, new_c1, "el control Bézier")?;
                    controls.push(ControlChange {
                        boundary_id: boundary.id.clone(),
                        side: ControlSide::Start,
                        previous: *c1,
                    });
                }
                if touches_end {
                    new_c2 = PointMm::new(c2.x + delta.x, c2.y + delta.y);
                    validate_control_point(doc, new_c2, "el control Bézier")?;
                    controls.push(ControlChange {
                        boundary_id: boundary.id.clone(),
                        side: ControlSide::End,
                        previous: *c2,
                    });
                }
                BoundaryGeometry::Cubic {
                    c1: new_c1,
                    c2: new_c2,
                }
            }
        };
        updates.push((boundary_i, geometry));
    }

    for (boundary_i, geometry) in updates {
        doc.boundaries[boundary_i].geometry = geometry;
    }
    let previous_x_mm = doc.nodes[index].x_mm;
    let previous_y_mm = doc.nodes[index].y_mm;
    doc.nodes[index].x_mm = target.x;
    doc.nodes[index].y_mm = target.y;
    Ok(EditInverse::MoveNode {
        node_id: node_id.to_string(),
        previous_x_mm,
        previous_y_mm,
        controls,
    })
}

fn move_control(
    doc: &mut VectorDocument,
    boundary_id: &str,
    side: ControlSide,
    target: PointMm,
) -> Result<EditInverse, VectorError> {
    let index = boundary_index(doc, boundary_id)?;
    validate_control_point(doc, target, "la posición del control Bézier")?;
    let previous = match &doc.boundaries[index].geometry {
        BoundaryGeometry::Cubic { c1, c2 } => match side {
            ControlSide::Start => *c1,
            ControlSide::End => *c2,
        },
        BoundaryGeometry::Line => {
            return Err(VectorError::InvalidEdit(
                "el límite no es una curva Bézier".to_string(),
            ));
        }
    };
    if vector_length(vector_between(previous, target)) <= 1e-9 {
        return Err(VectorError::InvalidEdit(
            "el control no se ha movido".to_string(),
        ));
    }
    set_control(doc, index, side, target)?;
    Ok(EditInverse::MoveControl(ControlChange {
        boundary_id: boundary_id.to_string(),
        side,
        previous,
    }))
}

fn set_node_type(
    doc: &mut VectorDocument,
    node_id: &str,
    node_type: NodeType,
) -> Result<EditInverse, VectorError> {
    let index = node_index(doc, node_id)?;
    let previous_node_type = doc.nodes[index].node_type;
    if previous_node_type == node_type {
        return Err(VectorError::InvalidEdit(
            "el nodo ya tiene ese tipo".to_string(),
        ));
    }
    let node_point = doc.nodes[index].point();
    let mut controls: Vec<ControlChange> = Vec::new();
    let mut updates: Vec<(usize, BoundaryGeometry)> = Vec::new();

    if node_type == NodeType::Smooth {
        let mut handles: Vec<(usize, ControlSide, PointMm)> = Vec::new();
        for (boundary_i, boundary) in doc.boundaries.iter().enumerate() {
            if let BoundaryGeometry::Cubic { c1, c2 } = &boundary.geometry {
                if boundary.start_node_id == node_id {
                    handles.push((boundary_i, ControlSide::Start, *c1));
                }
                if boundary.end_node_id == node_id {
                    handles.push((boundary_i, ControlSide::End, *c2));
                }
            }
        }
        if handles.len() >= 2 {
            let first_vector = vector_between(node_point, handles[0].2);
            let first_length = vector_length(first_vector);
            if first_length > 1e-9 {
                let axis = (first_vector.0 / first_length, first_vector.1 / first_length);
                for &(boundary_i, side, control) in handles.iter().skip(1) {
                    let vector = vector_between(node_point, control);
                    let length = vector_length(vector);
                    if length <= 1e-9 {
                        continue;
                    }
                    // Todas las manijas restantes se alinean en sentido opuesto
                    // a la primera conservando su longitud.
                    let aligned = PointMm::new(
                        node_point.x - axis.0 * length,
                        node_point.y - axis.1 * length,
                    );
                    validate_control_point(doc, aligned, "el control Bézier")?;
                    let geometry = match &doc.boundaries[boundary_i].geometry {
                        BoundaryGeometry::Cubic { c1, c2 } => match side {
                            ControlSide::Start => BoundaryGeometry::Cubic {
                                c1: aligned,
                                c2: *c2,
                            },
                            ControlSide::End => BoundaryGeometry::Cubic {
                                c1: *c1,
                                c2: aligned,
                            },
                        },
                        BoundaryGeometry::Line => BoundaryGeometry::Line,
                    };
                    controls.push(ControlChange {
                        boundary_id: doc.boundaries[boundary_i].id.clone(),
                        side,
                        previous: control,
                    });
                    updates.push((boundary_i, geometry));
                }
            }
        }
    }

    for (boundary_i, geometry) in updates {
        doc.boundaries[boundary_i].geometry = geometry;
    }
    doc.nodes[index].node_type = node_type;
    Ok(EditInverse::SetNodeType {
        node_id: node_id.to_string(),
        previous_node_type,
        controls,
    })
}

fn restore_controls(
    doc: &mut VectorDocument,
    controls: &[ControlChange],
) -> Result<(), VectorError> {
    for change in controls {
        let index = boundary_index(doc, &change.boundary_id)?;
        set_control(doc, index, change.side, change.previous)?;
    }
    Ok(())
}

fn apply_inverse(doc: &mut VectorDocument, inverse: &EditInverse) -> Result<(), VectorError> {
    match inverse {
        EditInverse::DeleteComponent(snapshot) => {
            let position = snapshot.component_index.min(doc.components.len());
            doc.components.insert(position, snapshot.component.clone());
            for boundary in &snapshot.boundaries {
                if !doc
                    .boundaries
                    .iter()
                    .any(|existing| existing.id == boundary.id)
                {
                    doc.boundaries.push(boundary.clone());
                }
            }
            for node in &snapshot.nodes {
                if !doc.nodes.iter().any(|existing| existing.id == node.id) {
                    doc.nodes.push(node.clone());
                }
            }
            Ok(())
        }
        EditInverse::AssignColor {
            component_id,
            previous_color_id,
        } => {
            let index = component_index(doc, component_id)?;
            doc.components[index].color_id = previous_color_id.clone();
            doc.components[index].region_id = region_id_for_color(previous_color_id);
            Ok(())
        }
        EditInverse::MoveNode {
            node_id,
            previous_x_mm,
            previous_y_mm,
            controls,
        } => {
            restore_controls(doc, controls)?;
            let index = node_index(doc, node_id)?;
            doc.nodes[index].x_mm = *previous_x_mm;
            doc.nodes[index].y_mm = *previous_y_mm;
            Ok(())
        }
        EditInverse::MoveControl(change) => restore_controls(doc, std::slice::from_ref(change)),
        EditInverse::SetNodeType {
            node_id,
            previous_node_type,
            controls,
        } => {
            restore_controls(doc, controls)?;
            let index = node_index(doc, node_id)?;
            doc.nodes[index].node_type = *previous_node_type;
            Ok(())
        }
    }
}

/// Aplica una operación vectorial validada, recalcula el estado derivado y la
/// registra en el historial vectorial.
pub fn apply_vec_edit(
    doc: &mut VectorDocument,
    history: &mut VectorHistory,
    map: &LabelMap,
    operation: VectorEditOperation,
) -> Result<(), VectorError> {
    let inverse = apply_operation(doc, &operation)?;
    if let Err(error) = rebuild_document(doc, Some(map)) {
        let _ = apply_inverse(doc, &inverse);
        let _ = rebuild_document(doc, Some(map));
        return Err(error);
    }
    doc.revision = doc.revision.saturating_add(1);
    history.push(HistoryEntry { operation, inverse });
    Ok(())
}

/// Deshace la última operación vectorial. Devuelve `false` si no hay nada
/// que deshacer.
pub fn undo_vec_edit(
    doc: &mut VectorDocument,
    history: &mut VectorHistory,
    map: &LabelMap,
) -> Result<bool, VectorError> {
    let Some(entry) = history.undo_stack.pop() else {
        return Ok(false);
    };
    let result = apply_inverse(doc, &entry.inverse).and_then(|_| rebuild_document(doc, Some(map)));
    match result {
        Ok(()) => {
            doc.revision = doc.revision.saturating_add(1);
            history.redo_stack.push(entry);
            Ok(true)
        }
        Err(error) => {
            let _ = rebuild_document(doc, Some(map));
            history.undo_stack.push(entry);
            Err(error)
        }
    }
}

/// Rehace la siguiente operación descartada por un deshacer. Devuelve `false`
/// si no hay nada que rehacer.
pub fn redo_vec_edit(
    doc: &mut VectorDocument,
    history: &mut VectorHistory,
    map: &LabelMap,
) -> Result<bool, VectorError> {
    let Some(entry) = history.redo_stack.pop() else {
        return Ok(false);
    };
    match apply_operation(doc, &entry.operation) {
        Ok(inverse) => match rebuild_document(doc, Some(map)) {
            Ok(()) => {
                doc.revision = doc.revision.saturating_add(1);
                history.undo_stack.push(HistoryEntry {
                    operation: entry.operation,
                    inverse,
                });
                Ok(true)
            }
            Err(error) => {
                let _ = rebuild_document(doc, Some(map));
                history.redo_stack.push(entry);
                Err(error)
            }
        },
        Err(error) => {
            history.redo_stack.push(entry);
            Err(error)
        }
    }
}

#[cfg(test)]
#[path = "edit_tests.rs"]
mod tests;
