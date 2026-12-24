import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
} from "react";
import { ZoomIn, ZoomOut } from "lucide-react";

import {
  applyProvisionalControlMove,
  applyProvisionalNodeMove,
  buildComponentPath,
  clampStagePointToDesignMm,
  componentCubicHandles,
  componentNodes,
  emptyProvisionalGeometry,
  indexVectorDocument,
  type ProvisionalGeometry,
} from "../../domain/vectorDocument";
import type { ControlSide, PointMm, VectorDocument } from "../../types/vector";
import { rgbToHex } from "../../utils/format";
import {
  ZOOM_BUTTON_STEP,
  ZOOM_MAX,
  ZOOM_MIN,
  ZOOM_WHEEL_FACTOR,
  clampViewport,
  computeImageLayout,
  fitViewport,
  zoomPercent,
  zoomViewportAtPoint,
  type ImageLayout,
  type StageSize,
  type ViewportState,
} from "../../utils/viewport";
import VectorEditorOverlay from "./VectorEditorOverlay";
import "../../styles/vectorization.css";

export type VectorViewMode = "raster" | "vector" | "overlay";

interface VectorStageProps {
  document: VectorDocument;
  /** URL de la preview raster de la misma revisión; `null` si está obsoleta. */
  rasterUrl: string | null;
  viewMode: VectorViewMode;
  overlayOpacity: number;
  selectedComponentId: string | null;
  selectedNodeId: string | null;
  editMode: boolean;
  /** Falso cuando el documento está obsoleto: se bloquean las ediciones. */
  editable: boolean;
  onSelectComponent: (componentId: string | null) => void;
  onSelectNode: (nodeId: string | null) => void;
  onCommitNodeMove: (nodeId: string, point: PointMm) => Promise<boolean> | boolean;
  onCommitControlMove: (
    boundaryId: string,
    side: ControlSide,
    point: PointMm,
  ) => Promise<boolean> | boolean;
}

type DragInteraction =
  | {
      kind: "pan";
      pointerId: number;
      startX: number;
      startY: number;
      startZoom: number;
      startOffsetX: number;
      startOffsetY: number;
      moved: boolean;
    }
  | {
      kind: "node";
      pointerId: number;
      nodeId: string;
      target: PointMm;
      moved: boolean;
    }
  | {
      kind: "control";
      pointerId: number;
      boundaryId: string;
      side: ControlSide;
      target: PointMm;
      moved: boolean;
    };

const SCALE_CANDIDATES_MM = [1, 2, 5, 10, 20, 50, 100, 200];

/**
 * Visor vectorial en SVG nativo.
 *
 * Dibuja los componentes del documento a partir de sus límites tipados y
 * reutiliza la matemática de `viewport.ts` para encaje, zoom y pan. Los
 * arrastres de nodos y manijas son provisionales hasta soltar, cuando se
 * confirman en Rust con una única operación atómica.
 */
export default function VectorStage({
  document,
  rasterUrl,
  viewMode,
  overlayOpacity,
  selectedComponentId,
  selectedNodeId,
  editMode,
  editable,
  onSelectComponent,
  onSelectNode,
  onCommitNodeMove,
  onCommitControlMove,
}: VectorStageProps) {
  const stageRef = useRef<HTMLDivElement>(null);
  const interactionRef = useRef<DragInteraction | null>(null);
  const provisionalRef = useRef<ProvisionalGeometry | null>(null);

  const [stageSize, setStageSize] = useState<StageSize>({ width: 640, height: 420 });
  const [viewport, setViewport] = useState<ViewportState>(fitViewport);
  const [isPanning, setIsPanning] = useState(false);
  const [provisional, setProvisional] = useState<ProvisionalGeometry | null>(null);

  const viewportRef = useRef(viewport);
  viewportRef.current = viewport;
  provisionalRef.current = provisional;

  const index = useMemo(() => indexVectorDocument(document), [document]);
  const design = {
    widthMm: document.transform.designWidthMm,
    heightMm: document.transform.designHeightMm,
  };
  const aspect =
    design.widthMm > 0 && design.heightMm > 0
      ? design.widthMm / design.heightMm
      : 1;
  const aspectRef = useRef(aspect);
  aspectRef.current = aspect;

  const layout = computeImageLayout(stageSize, aspect, viewport);
  const selectedComponent = selectedComponentId
    ? index.componentsById.get(selectedComponentId) ?? null
    : null;
  const showEditorOverlay = Boolean(editMode && editable && selectedComponent && layout);
  const selectedNodes =
    showEditorOverlay && selectedComponent
      ? componentNodes(selectedComponent, index)
      : [];
  const selectedHandles =
    showEditorOverlay && selectedComponent
      ? componentCubicHandles(selectedComponent, index, provisional ?? undefined)
      : [];
  const nodeRadiusMm =
    layout && layout.width > 0 ? (5 * design.widthMm) / layout.width : 0.25;
  const handleRadiusMm = nodeRadiusMm * 0.7;

  useEffect(() => {
    const stage = stageRef.current;
    if (!stage) return;
    const updateSize = () => {
      const rect = stage.getBoundingClientRect();
      setStageSize((previous) =>
        Math.abs(previous.width - rect.width) < 0.5 &&
        Math.abs(previous.height - rect.height) < 0.5
          ? previous
          : { width: rect.width, height: rect.height },
      );
    };
    updateSize();
    if (typeof ResizeObserver === "undefined") {
      window.addEventListener("resize", updateSize);
      return () => window.removeEventListener("resize", updateSize);
    }
    const observer = new ResizeObserver(updateSize);
    observer.observe(stage);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const stage = stageRef.current;
    if (!stage) return;
    const handleWheel = (event: WheelEvent) => {
      event.preventDefault();
      if (event.deltaY === 0) return;
      const rect = stage.getBoundingClientRect();
      if (!(rect.width > 0 && rect.height > 0)) return;
      const current = viewportRef.current;
      const factor = event.deltaY < 0 ? ZOOM_WHEEL_FACTOR : 1 / ZOOM_WHEEL_FACTOR;
      setViewport(
        zoomViewportAtPoint(
          { width: rect.width, height: rect.height },
          aspectRef.current,
          current,
          current.zoom * factor,
          event.clientX - rect.left,
          event.clientY - rect.top,
        ),
      );
    };
    stage.addEventListener("wheel", handleWheel, { passive: false });
    return () => stage.removeEventListener("wheel", handleWheel);
  }, []);

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      if (!interactionRef.current && !provisionalRef.current) return;
      interactionRef.current = null;
      setProvisional(null);
      setIsPanning(false);
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, []);

  function getMetrics(): {
    rect: DOMRect;
    layout: ImageLayout;
    stage: StageSize;
  } | null {
    const stage = stageRef.current;
    if (!stage) return null;
    const rect = stage.getBoundingClientRect();
    const currentStage = { width: rect.width, height: rect.height };
    const currentLayout = computeImageLayout(
      currentStage,
      aspectRef.current,
      viewportRef.current,
    );
    if (!currentLayout) return null;
    return { rect, layout: currentLayout, stage: currentStage };
  }

  function changeZoomAtCenter(factor: number) {
    const metrics = getMetrics();
    if (!metrics) return;
    const current = viewportRef.current;
    setViewport(
      zoomViewportAtPoint(
        metrics.stage,
        aspectRef.current,
        current,
        current.zoom * factor,
        metrics.rect.width / 2,
        metrics.rect.height / 2,
      ),
    );
  }

  function designPointFromClient(
    metrics: { rect: DOMRect; layout: ImageLayout },
    clientX: number,
    clientY: number,
  ): PointMm {
    return clampStagePointToDesignMm(
      clientX - metrics.rect.left,
      clientY - metrics.rect.top,
      metrics.layout,
      design,
    );
  }

  function startPan(event: ReactPointerEvent<HTMLDivElement>, stage: HTMLDivElement) {
    event.preventDefault();
    stage.setPointerCapture(event.pointerId);
    const current = viewportRef.current;
    interactionRef.current = {
      kind: "pan",
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      startZoom: current.zoom,
      startOffsetX: current.offsetX,
      startOffsetY: current.offsetY,
      moved: false,
    };
    setIsPanning(true);
  }

  function handlePointerDown(event: ReactPointerEvent<HTMLDivElement>) {
    const stage = stageRef.current;
    if (!stage) return;
    if ((event.target as HTMLElement).closest(".vector-zoom")) return;
    if (event.button !== 0 && event.button !== 1) return;
    if (event.button === 1) {
      startPan(event, stage);
      return;
    }
    const metrics = getMetrics();
    if (!metrics) return;
    const target = event.target as Element;

    if (editable && editMode) {
      const nodeElement = target.closest("[data-node-id]");
      if (nodeElement) {
        const nodeId = nodeElement.getAttribute("data-node-id");
        if (nodeId) {
          event.preventDefault();
          event.stopPropagation();
          stage.setPointerCapture(event.pointerId);
          onSelectNode(nodeId);
          const node = index.nodesById.get(nodeId);
          interactionRef.current = {
            kind: "node",
            pointerId: event.pointerId,
            nodeId,
            target: node ? { x: node.xMm, y: node.yMm } : { x: 0, y: 0 },
            moved: false,
          };
          return;
        }
      }
      const handleElement = target.closest("[data-handle-id]");
      if (handleElement) {
        const boundaryId = handleElement.getAttribute("data-handle-id");
        const side = handleElement.getAttribute("data-handle-side");
        if (boundaryId && (side === "start" || side === "end")) {
          const boundary = index.boundariesById.get(boundaryId);
          if (boundary && boundary.geometry.type === "cubic") {
            event.preventDefault();
            event.stopPropagation();
            stage.setPointerCapture(event.pointerId);
            onSelectNode(
              side === "start" ? boundary.startNodeId : boundary.endNodeId,
            );
            interactionRef.current = {
              kind: "control",
              pointerId: event.pointerId,
              boundaryId,
              side,
              target:
                side === "start" ? boundary.geometry.c1 : boundary.geometry.c2,
              moved: false,
            };
            return;
          }
        }
      }
    }

    const componentElement = target.closest("[data-component-id]");
    if (componentElement) {
      onSelectComponent(componentElement.getAttribute("data-component-id"));
      return;
    }
    onSelectComponent(null);
    startPan(event, stage);
  }

  function handlePointerMove(event: ReactPointerEvent<HTMLDivElement>) {
    const interaction = interactionRef.current;
    if (!interaction || interaction.pointerId !== event.pointerId) return;
    const metrics = getMetrics();
    if (!metrics) return;
    if (interaction.kind === "pan") {
      const dx = event.clientX - interaction.startX;
      const dy = event.clientY - interaction.startY;
      if (Math.abs(dx) > 1 || Math.abs(dy) > 1) interaction.moved = true;
      setViewport(
        clampViewport(metrics.stage, aspectRef.current, {
          zoom: interaction.startZoom,
          offsetX: interaction.startOffsetX + dx,
          offsetY: interaction.startOffsetY + dy,
        }),
      );
      return;
    }
    const target = designPointFromClient(metrics, event.clientX, event.clientY);
    interaction.target = target;
    interaction.moved = true;
    const base = provisionalRef.current ?? emptyProvisionalGeometry();
    if (interaction.kind === "node") {
      setProvisional(applyProvisionalNodeMove(index, interaction.nodeId, target, base));
    } else {
      setProvisional(
        applyProvisionalControlMove(
          interaction.boundaryId,
          interaction.side,
          target,
          base,
        ),
      );
    }
  }

  async function handlePointerUp(event: ReactPointerEvent<HTMLDivElement>) {
    const interaction = interactionRef.current;
    if (!interaction || interaction.pointerId !== event.pointerId) return;
    interactionRef.current = null;
    const stage = stageRef.current;
    if (stage && stage.hasPointerCapture(event.pointerId)) {
      stage.releasePointerCapture(event.pointerId);
    }
    if (interaction.kind === "pan") {
      setIsPanning(false);
      return;
    }
    if (!interaction.moved) return;
    const metrics = getMetrics();
    const target = metrics
      ? designPointFromClient(metrics, event.clientX, event.clientY)
      : interaction.target;
    try {
      if (interaction.kind === "node") {
        await onCommitNodeMove(interaction.nodeId, target);
      } else {
        await onCommitControlMove(interaction.boundaryId, interaction.side, target);
      }
    } finally {
      setProvisional(null);
    }
  }

  const showRaster =
    Boolean(rasterUrl) && (viewMode === "raster" || viewMode === "overlay");
  const showVector = viewMode === "vector" || viewMode === "overlay";
  const rasterOpacity =
    viewMode === "raster" ? 1 : viewMode === "overlay" ? overlayOpacity : 0;
  const cssPxPerMm = layout && design.widthMm > 0 ? layout.width / design.widthMm : 0;
  let scaleBar: { mm: number; px: number } | null = null;
  if (cssPxPerMm > 0) {
    const desiredMm = 80 / cssPxPerMm;
    const mm =
      [...SCALE_CANDIDATES_MM].reverse().find((candidate) => candidate <= desiredMm) ??
      SCALE_CANDIDATES_MM[0];
    scaleBar = { mm, px: mm * cssPxPerMm };
  }

  return (
    <div
      className={`vector-stage${isPanning ? " is-panning" : ""}${
        editMode && editable ? " is-editing" : ""
      }`}
      ref={stageRef}
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onPointerUp={handlePointerUp}
      onPointerCancel={handlePointerUp}
    >
      {layout && (
        <div
          className="vector-stage__scene"
          style={{
            left: `${layout.left}px`,
            top: `${layout.top}px`,
            width: `${layout.width}px`,
            height: `${layout.height}px`,
          }}
        >
          {showRaster && rasterUrl && (
            <img
              className="vector-stage__raster"
              src={rasterUrl}
              alt="Resultado raster procesado de la misma revisión"
              style={{ opacity: rasterOpacity }}
              draggable={false}
            />
          )}
          {showVector && (
            <svg
              className="vector-stage__svg"
              viewBox={`0 0 ${design.widthMm} ${design.heightMm}`}
              preserveAspectRatio="none"
              role="img"
              aria-label={`Documento vectorial con ${document.components.length} componentes en ${document.palette.length} colores`}
            >
              <g className="vector-shapes">
                {document.components.map((component) => {
                  const color = index.colorsById.get(component.colorId);
                  const fill = color ? rgbToHex(color) : "#18181b";
                  const selected = component.id === selectedComponentId;
                  return (
                    <path
                      key={component.id}
                      d={buildComponentPath(component, index, provisional ?? undefined)}
                      fill={fill}
                      fillRule="nonzero"
                      className={`vector-shape${selected ? " is-selected" : ""}`}
                      data-component-id={component.id}
                    />
                  );
                })}
              </g>
              {showEditorOverlay && (
                <VectorEditorOverlay
                  index={index}
                  nodes={selectedNodes}
                  handles={selectedHandles}
                  provisional={provisional}
                  selectedNodeId={selectedNodeId}
                  nodeRadiusMm={nodeRadiusMm}
                  handleRadiusMm={handleRadiusMm}
                />
              )}
            </svg>
          )}
        </div>
      )}

      {scaleBar && (
        <div
          className="vector-scale"
          aria-label={`Escala de referencia: ${scaleBar.mm} milímetros`}
        >
          <span className="vector-scale__bar" style={{ width: `${scaleBar.px}px` }} />
          <span className="vector-scale__label">{scaleBar.mm} mm</span>
        </div>
      )}

      <p className="vector-stage__hint" role="status">
        {editable && editMode && selectedComponent
          ? "Arrastra un nodo para moverlo o una manija para ajustar la curva. Escape cancela el arrastre."
          : "Haz clic en una región para seleccionarla."}
      </p>

      <div className="vector-zoom" role="group" aria-label="Zoom del visor vectorial">
        <button
          type="button"
          className="vector-zoom__button"
          aria-label="Alejar"
          title="Alejar"
          disabled={viewport.zoom <= ZOOM_MIN}
          onClick={() => changeZoomAtCenter(1 / ZOOM_BUTTON_STEP)}
        >
          <ZoomOut size={15} aria-hidden="true" />
        </button>
        <output className="vector-zoom__value" aria-label="Zoom del visor">
          {zoomPercent(viewport.zoom)}%
        </output>
        <button
          type="button"
          className="vector-zoom__button"
          aria-label="Acercar"
          title="Acercar"
          disabled={viewport.zoom >= ZOOM_MAX}
          onClick={() => changeZoomAtCenter(ZOOM_BUTTON_STEP)}
        >
          <ZoomIn size={15} aria-hidden="true" />
        </button>
        <button
          type="button"
          className="vector-zoom__fit"
          onClick={() => setViewport(fitViewport())}
          disabled={
            viewport.zoom === ZOOM_MIN &&
            viewport.offsetX === 0 &&
            viewport.offsetY === 0
          }
        >
          Ajustar
        </button>
      </div>
    </div>
  );
}


