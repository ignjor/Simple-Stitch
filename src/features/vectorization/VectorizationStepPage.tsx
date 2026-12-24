import { useEffect } from "react";
import { Navigate } from "react-router";

import { findHoopPreset } from "../../domain/hoops";
import { buildPreviewUrl } from "../../services/previewUrl";
import { useProjectStore } from "../../stores/projectStore";
import { designSignature, useVectorStore } from "../../stores/vectorStore";
import type { ControlSide, PointMm } from "../../types/vector";
import VectorizationView from "./VectorizationView";
import "../../styles/vectorization.css";

function roundMm(value: number): number {
  return Math.round(value * 10000) / 10000;
}

/**
 * Contenedor del paso 4: conecta el estado del proyecto y del documento
 * vectorial con la vista. La vectorización es una acción explícita; el
 * documento lo genera y valida Rust a partir del resultado procesado en
 * memoria.
 */
export default function VectorizationStepPage() {
  const source = useProjectStore((state) => state.source);
  const selectedHoopId = useProjectStore((state) => state.selectedHoopId);
  const designSize = useProjectStore((state) => state.designSize);
  const previewResultRevision = useProjectStore(
    (state) => state.preview?.revision ?? null,
  );

  const document = useVectorStore((state) => state.document);
  const documentDesignSignature = useVectorStore(
    (state) => state.documentDesignSignature,
  );
  const stale = useVectorStore((state) => state.stale);
  const canUndo = useVectorStore((state) => state.canUndo);
  const canRedo = useVectorStore((state) => state.canRedo);
  const inputInfo = useVectorStore((state) => state.inputInfo);
  const isLoadingInput = useVectorStore((state) => state.isLoadingInput);
  const isVectorizing = useVectorStore((state) => state.isVectorizing);
  const error = useVectorStore((state) => state.error);
  const selectedComponentId = useVectorStore(
    (state) => state.selectedComponentId,
  );
  const selectedNodeId = useVectorStore((state) => state.selectedNodeId);
  const editMode = useVectorStore((state) => state.editMode);
  const alphaThreshold = useVectorStore((state) => state.alphaThreshold);

  const sourceId = source?.sourceId ?? null;
  useEffect(() => {
    const store = useVectorStore.getState();
    store.syncSource(sourceId);
    if (sourceId) {
      void useVectorStore.getState().refreshInput();
      void useVectorStore.getState().refreshDocument();
    }
  }, [sourceId, previewResultRevision]);

  if (!source) {
    return <Navigate to="/nuevo-proyecto/imagen" replace />;
  }
  const hoop = findHoopPreset(selectedHoopId);
  if (!hoop || !designSize) {
    return <Navigate to="/nuevo-proyecto/bastidor" replace />;
  }

  const currentSignature = designSignature(hoop.id, designSize);
  const designChanged =
    document !== null &&
    documentDesignSignature !== null &&
    documentDesignSignature !== currentSignature;
  const outdated = Boolean(document) && (stale || designChanged);
  const rasterUrl =
    document && !outdated
      ? buildPreviewUrl(source.sourceId, "result", document.rasterRevision)
      : null;

  const store = useVectorStore.getState();

  function handleCommitNodeMove(nodeId: string, point: PointMm): Promise<boolean> {
    return store.applyEdit({
      type: "moveNode",
      nodeId,
      xMm: roundMm(point.x),
      yMm: roundMm(point.y),
    });
  }

  function handleCommitControlMove(
    boundaryId: string,
    side: ControlSide,
    point: PointMm,
  ): Promise<boolean> {
    return store.applyEdit({
      type: "moveControl",
      boundaryId,
      side,
      xMm: roundMm(point.x),
      yMm: roundMm(point.y),
    });
  }

  function handleSelectColorForComponent(colorId: string) {
    if (!selectedComponentId) return;
    void store.applyEdit({
      type: "assignColor",
      componentId: selectedComponentId,
      colorId,
    });
  }

  function handleDeleteComponent() {
    if (!selectedComponentId) return;
    void store.applyEdit({
      type: "deleteComponent",
      componentId: selectedComponentId,
    });
  }

  function handleSetNodeType(nodeType: "corner" | "smooth") {
    if (!selectedNodeId) return;
    void store.applyEdit({ type: "setNodeType", nodeId: selectedNodeId, nodeType });
  }

  return (
    <VectorizationView
      hoopName={hoop.name}
      designSize={designSize}
      document={document}
      rasterUrl={rasterUrl}
      outdated={outdated}
      stale={stale}
      designChanged={designChanged}
      canUndo={canUndo}
      canRedo={canRedo}
      inputInfo={inputInfo}
      isLoadingInput={isLoadingInput}
      isVectorizing={isVectorizing}
      error={error}
      selectedComponentId={selectedComponentId}
      selectedNodeId={selectedNodeId}
      editMode={editMode}
      alphaThreshold={alphaThreshold}
      onAlphaThresholdChange={store.setAlphaThreshold}
      onVectorize={() => void store.vectorize()}
      onClearError={store.clearError}
      onUndo={() => void store.undo()}
      onRedo={() => void store.redo()}
      onSelectComponent={store.selectComponent}
      onSelectNode={store.selectNode}
      onToggleEditMode={() => store.setEditMode(!editMode)}
      onCommitNodeMove={handleCommitNodeMove}
      onCommitControlMove={handleCommitControlMove}
      onSelectColorForComponent={handleSelectColorForComponent}
      onDeleteComponent={handleDeleteComponent}
      onSetNodeType={handleSetNodeType}
    />
  );
}
