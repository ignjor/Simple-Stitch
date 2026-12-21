import { create } from "zustand";

import { findHoopPreset } from "../domain/hoops";
import * as vectorService from "../services/vectorService";
import { VectorServiceError } from "../services/vectorService";
import { toUiError, type UiError } from "../types/errors";
import type {
  VectorDocument,
  VectorEditOperation,
  VectorEnvelope,
  VectorInputInfo,
} from "../types/vector";
import { useProjectStore } from "./projectStore";

/** Firma de la configuración física con la que se vectorizó el documento. */
export function designSignature(
  hoopId: string | null,
  design: { widthMm: number; heightMm: number } | null,
): string | null {
  if (!hoopId || !design) return null;
  return `${hoopId}|${design.widthMm.toFixed(2)}x${design.heightMm.toFixed(2)}`;
}

export interface VectorState {
  sourceId: string | null;
  document: VectorDocument | null;
  documentDesignSignature: string | null;
  stale: boolean;
  canUndo: boolean;
  canRedo: boolean;
  rasterRevision: number | null;
  inputInfo: VectorInputInfo | null;
  isLoadingInput: boolean;
  isVectorizing: boolean;
  error: UiError | null;
  nextRequestId: number;
  activeRequestId: number;
  selectedComponentId: string | null;
  selectedNodeId: string | null;
  editMode: boolean;
  alphaThreshold: number;

  syncSource: (sourceId: string | null) => void;
  refreshInput: () => Promise<void>;
  setAlphaThreshold: (value: number) => void;
  vectorize: () => Promise<void>;
  refreshDocument: () => Promise<void>;
  applyEdit: (operation: VectorEditOperation) => Promise<boolean>;
  undo: () => Promise<void>;
  redo: () => Promise<void>;
  selectComponent: (componentId: string | null) => void;
  selectNode: (nodeId: string | null) => void;
  setEditMode: (value: boolean) => void;
  clearError: () => void;
  release: () => void;
}

const EMPTY_DOCUMENT_STATE = {
  document: null,
  documentDesignSignature: null,
  stale: false,
  canUndo: false,
  canRedo: false,
  rasterRevision: null,
  selectedComponentId: null,
  selectedNodeId: null,
  editMode: false,
} as const;

function currentProjectSignature(): string | null {
  const project = useProjectStore.getState();
  return designSignature(project.selectedHoopId, project.designSize);
}

function signatureFromDocument(document: VectorDocument | null): string | null {
  if (!document) return null;
  return designSignature(document.transform.hoopId, {
    widthMm: document.transform.designWidthMm,
    heightMm: document.transform.designHeightMm,
  });
}

/**
 * Estado de la etapa de vectorización (no persistido).
 *
 * Mantiene el documento autoritativo que entrega Rust, su estado de
 * obsolescencia, la selección, el historial vectorial y la información de
 * entrada. Las peticiones de vectorización llevan un `requestId` creciente y
 * las respuestas o errores obsoletos se descartan.
 */
export const useVectorStore = create<VectorState>()((set, get) => {
  function applyEnvelope(envelope: VectorEnvelope) {
    const state = get();
    if (state.sourceId !== envelope.sourceId) return;
    const nextComponentId = envelope.document?.components.some(
      (component) => component.id === state.selectedComponentId,
    )
      ? state.selectedComponentId
      : null;
    const nextNodeId =
      nextComponentId &&
      envelope.document?.nodes.some((node) => node.id === state.selectedNodeId)
        ? state.selectedNodeId
        : null;
    set({
      document: envelope.document,
      documentDesignSignature: signatureFromDocument(envelope.document),
      stale: envelope.stale,
      canUndo: envelope.canUndo,
      canRedo: envelope.canRedo,
      rasterRevision: envelope.rasterRevision,
      selectedComponentId: nextComponentId,
      selectedNodeId: nextNodeId,
      editMode: envelope.document ? state.editMode : false,
    });
  }

  return {
    sourceId: null,
    ...EMPTY_DOCUMENT_STATE,
    inputInfo: null,
    isLoadingInput: false,
    isVectorizing: false,
    error: null,
    nextRequestId: 0,
    activeRequestId: 0,
    alphaThreshold: 128,

    syncSource: (sourceId) => {
      const state = get();
      if (state.sourceId === sourceId) return;
      if (state.sourceId) {
        void vectorService.releaseVectorDocument(state.sourceId);
      }
      set({
        sourceId,
        ...EMPTY_DOCUMENT_STATE,
        inputInfo: null,
        isLoadingInput: false,
        isVectorizing: false,
        error: null,
        activeRequestId: 0,
      });
    },

    refreshInput: async () => {
      const sourceId = get().sourceId;
      if (!sourceId) return;
      set({ isLoadingInput: true });
      try {
        const info = await vectorService.inspectVectorInput(sourceId);
        if (get().sourceId !== sourceId) return;
        set({ inputInfo: info, isLoadingInput: false });
      } catch (error) {
        if (get().sourceId !== sourceId) return;
        set({ isLoadingInput: false, error: toUiError(error) });
      }
    },

    setAlphaThreshold: (value) => {
      const clamped = Math.min(255, Math.max(1, Math.round(value)));
      set({ alphaThreshold: clamped });
    },

    vectorize: async () => {
      const state = get();
      const project = useProjectStore.getState();
      const source = project.source;
      if (!state.sourceId || !source || source.sourceId !== state.sourceId) return;
      const hoop = findHoopPreset(project.selectedHoopId);
      const design = project.designSize;
      if (!hoop || !design) {
        set({
          error: {
            code: "vectorization_unavailable",
            message:
              "Selecciona un bastidor y define el tamaño del diseño antes de vectorizar.",
          },
        });
        return;
      }
      const requestId = state.nextRequestId + 1;
      set({
        nextRequestId: requestId,
        activeRequestId: requestId,
        isVectorizing: true,
        error: null,
      });
      try {
        const result = await vectorService.vectorizeImage(
          state.sourceId,
          {
            alphaThreshold: state.alphaThreshold,
            hoopId: hoop.id,
            hoopWidthMm: hoop.widthMm,
            hoopHeightMm: hoop.heightMm,
            designWidthMm: design.widthMm,
            designHeightMm: design.heightMm,
          },
          requestId,
        );
        const current = get();
        if (current.sourceId !== state.sourceId) return;
        if (current.activeRequestId !== requestId) return;
        if (!result.applied || result.requestId !== requestId) {
          set({ isVectorizing: false });
          return;
        }
        applyEnvelope(result);
        set({
          isVectorizing: false,
          selectedComponentId: null,
          selectedNodeId: null,
          editMode: false,
          error: null,
        });
      } catch (error) {
        const current = get();
        if (current.sourceId !== state.sourceId) return;
        if (current.activeRequestId !== requestId) return;
        set({ isVectorizing: false, error: toUiError(error) });
      }
    },

    refreshDocument: async () => {
      const sourceId = get().sourceId;
      if (!sourceId) return;
      try {
        const envelope = await vectorService.getVectorDocument(sourceId);
        if (get().sourceId !== sourceId) return;
        applyEnvelope(envelope);
      } catch (error) {
        if (get().sourceId !== sourceId) return;
        set({ error: toUiError(error) });
      }
    },

    applyEdit: async (operation) => {
      const state = get();
      const sourceId = state.sourceId;
      if (!sourceId || !state.document) return false;
      if (state.stale) {
        set({
          error: {
            code: "vector_stale",
            message:
              "El resultado raster cambió desde la vectorización. Vuelve a vectorizar antes de editar.",
          },
        });
        return false;
      }
      if (state.documentDesignSignature !== currentProjectSignature()) {
        set({
          error: {
            code: "vector_stale",
            message:
              "El bastidor o el tamaño del diseño cambiaron desde la vectorización. Vuelve a vectorizar antes de editar.",
          },
        });
        return false;
      }
      try {
        const result = await vectorService.applyVectorEdit(sourceId, operation);
        if (get().sourceId !== sourceId) return false;
        applyEnvelope(result);
        set({ error: null });
        return result.changed;
      } catch (error) {
        if (get().sourceId !== sourceId) return false;
        const uiError = toUiError(error);
        if (error instanceof VectorServiceError && error.code === "vector_stale") {
          set({ stale: true, error: uiError });
        } else {
          set({ error: uiError });
        }
        return false;
      }
    },

    undo: async () => {
      const sourceId = get().sourceId;
      if (!sourceId || !get().document) return;
      try {
        const result = await vectorService.undoVectorEdit(sourceId);
        if (get().sourceId !== sourceId) return;
        applyEnvelope(result);
        set({ error: null });
      } catch (error) {
        if (get().sourceId !== sourceId) return;
        set({ error: toUiError(error) });
      }
    },

    redo: async () => {
      const sourceId = get().sourceId;
      if (!sourceId || !get().document) return;
      try {
        const result = await vectorService.redoVectorEdit(sourceId);
        if (get().sourceId !== sourceId) return;
        applyEnvelope(result);
        set({ error: null });
      } catch (error) {
        if (get().sourceId !== sourceId) return;
        set({ error: toUiError(error) });
      }
    },

    selectComponent: (componentId) => {
      set((state) => ({
        selectedComponentId: componentId,
        selectedNodeId:
          state.selectedComponentId === componentId ? state.selectedNodeId : null,
      }));
    },

    selectNode: (nodeId) => set({ selectedNodeId: nodeId }),

    setEditMode: (value) => set({ editMode: value }),

    clearError: () => set({ error: null }),

    release: () => {
      const sourceId = get().sourceId;
      if (sourceId) {
        void vectorService.releaseVectorDocument(sourceId);
      }
      set({
        ...EMPTY_DOCUMENT_STATE,
        inputInfo: null,
        isLoadingInput: false,
        isVectorizing: false,
        error: null,
        activeRequestId: 0,
      });
    },
  };
});

