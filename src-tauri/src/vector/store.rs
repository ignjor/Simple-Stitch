//! Almacén en memoria de los documentos vectoriales de la sesión.
//!
//! Mantiene la versión autoritativa del documento por origen, su historial
//! vectorial propio y el mapa de etiquetas raster de origen para recalcular la
//! comparación tras cada edición. Detecta documentos obsoletos cuando el
//! resultado raster cambia y descarta respuestas de peticiones antiguas.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::vector::edit::{
    VectorEditOperation, VectorHistory, apply_vec_edit, redo_vec_edit, undo_vec_edit,
};
use crate::vector::error::VectorError;
use crate::vector::label_map::LabelMap;
use crate::vector::model::VectorDocument;
use crate::vector::vectorize::{VectorizeInput, vectorize};

struct StoredVector {
    document: VectorDocument,
    history: VectorHistory,
    label_map: Arc<LabelMap>,
    last_request_id: u32,
    raster_revision: u64,
}

/// Resultado de una operación que devuelve el documento actualizado.
#[derive(Debug, Clone)]
pub struct VectorSnapshot {
    pub document: VectorDocument,
    pub can_undo: bool,
    pub can_redo: bool,
    /// Revisión raster con la que se generó el documento.
    pub raster_revision: u64,
}

/// Resultado de vectorizar: indica si la respuesta se aplicó o era obsoleta.
#[derive(Debug, Clone)]
pub struct VectorizeOutcome {
    pub applied: bool,
    pub snapshot: VectorSnapshot,
}

/// Resultado de una edición, deshacer o rehacer.
#[derive(Debug, Clone)]
pub struct EditOutcomeVector {
    pub changed: bool,
    pub snapshot: VectorSnapshot,
}

/// Almacén en memoria de documentos vectoriales por `sourceId`.
pub struct VectorStore {
    documents: Mutex<HashMap<String, StoredVector>>,
}

impl VectorStore {
    pub fn new() -> Self {
        Self {
            documents: Mutex::new(HashMap::new()),
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, StoredVector>> {
        self.documents
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn snapshot_of(stored: &StoredVector) -> VectorSnapshot {
        VectorSnapshot {
            document: stored.document.clone(),
            can_undo: stored.history.can_undo(),
            can_redo: stored.history.can_redo(),
            raster_revision: stored.raster_revision,
        }
    }

    /// Vectoriza el resultado procesado y guarda el documento si la petición
    /// es la más reciente para ese origen. El cálculo pesado se hace fuera del
    /// bloqueo del almacén.
    pub fn vectorize(
        &self,
        request_id: u32,
        input: &VectorizeInput,
    ) -> Result<VectorizeOutcome, VectorError> {
        let output = vectorize(input)?;
        let mut documents = self.lock();
        if let Some(existing) = documents.get(input.source_id)
            && request_id < existing.last_request_id
        {
            return Ok(VectorizeOutcome {
                applied: false,
                snapshot: Self::snapshot_of(existing),
            });
        }
        let stored = StoredVector {
            document: output.document,
            history: VectorHistory::new(),
            label_map: output.label_map,
            last_request_id: request_id,
            raster_revision: input.raster_revision,
        };
        let snapshot = Self::snapshot_of(&stored);
        documents.insert(input.source_id.to_string(), stored);
        Ok(VectorizeOutcome {
            applied: true,
            snapshot,
        })
    }

    /// Devuelve una instantánea del documento vigente para un origen.
    pub fn snapshot(&self, source_id: &str) -> Option<VectorSnapshot> {
        self.lock().get(source_id).map(Self::snapshot_of)
    }

    fn lock_fresh<'a>(
        documents: &'a mut HashMap<String, StoredVector>,
        source_id: &str,
        current_raster_revision: Option<u64>,
    ) -> Result<&'a mut StoredVector, VectorError> {
        let stored = documents
            .get_mut(source_id)
            .ok_or(VectorError::DocumentNotFound)?;
        match current_raster_revision {
            Some(revision) if revision == stored.raster_revision => Ok(stored),
            _ => Err(VectorError::StaleDocument),
        }
    }

    /// Aplica una edición vectorial validada sobre el documento vigente.
    pub fn apply_edit(
        &self,
        source_id: &str,
        operation: VectorEditOperation,
        current_raster_revision: Option<u64>,
    ) -> Result<EditOutcomeVector, VectorError> {
        let mut documents = self.lock();
        let stored = Self::lock_fresh(&mut documents, source_id, current_raster_revision)?;
        let map = Arc::clone(&stored.label_map);
        apply_vec_edit(&mut stored.document, &mut stored.history, &map, operation)?;
        Ok(EditOutcomeVector {
            changed: true,
            snapshot: Self::snapshot_of(stored),
        })
    }

    /// Deshace la última operación vectorial si existe.
    pub fn undo(
        &self,
        source_id: &str,
        current_raster_revision: Option<u64>,
    ) -> Result<EditOutcomeVector, VectorError> {
        let mut documents = self.lock();
        let stored = Self::lock_fresh(&mut documents, source_id, current_raster_revision)?;
        let map = Arc::clone(&stored.label_map);
        let changed = undo_vec_edit(&mut stored.document, &mut stored.history, &map)?;
        Ok(EditOutcomeVector {
            changed,
            snapshot: Self::snapshot_of(stored),
        })
    }

    /// Rehace la siguiente operación vectorial si existe.
    pub fn redo(
        &self,
        source_id: &str,
        current_raster_revision: Option<u64>,
    ) -> Result<EditOutcomeVector, VectorError> {
        let mut documents = self.lock();
        let stored = Self::lock_fresh(&mut documents, source_id, current_raster_revision)?;
        let map = Arc::clone(&stored.label_map);
        let changed = redo_vec_edit(&mut stored.document, &mut stored.history, &map)?;
        Ok(EditOutcomeVector {
            changed,
            snapshot: Self::snapshot_of(stored),
        })
    }

    /// Libera el documento y el mapa de etiquetas de un origen.
    pub fn remove(&self, source_id: &str) {
        self.lock().remove(source_id);
    }
}

impl Default for VectorStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
