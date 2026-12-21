import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
} from "react";
import { LoaderCircle, ZoomIn, ZoomOut } from "lucide-react";

import type { EditStrokeTool } from "../../types/image";
import type { NormalizedPoint } from "../../utils/geometry";
import { appendLassoPoint, beginLasso, finishLasso } from "../../utils/lasso";
import {
  ZOOM_BUTTON_STEP,
  ZOOM_MAX,
  ZOOM_MIN,
  ZOOM_WHEEL_FACTOR,
  brushDiameterCss,
  brushRadiusInPreview,
  clampStagePointToImageNormalized,
  clampViewport,
  computeImageLayout,
  fitViewport,
  mapStagePointToImageNormalized,
  zoomPercent,
  zoomViewportAtPoint,
  type ImageLayout,
  type StageSize,
  type ViewportState,
} from "../../utils/viewport";
import "./processing.css";

export type PreviewViewMode = "compare" | "result" | "original";
export type CanvasTool = "pan" | "region" | "lasso" | "erase" | "restore";

interface PreviewCompareProps {
  originalUrl: string;
  resultUrl: string;
  imageAspectRatio: number;
  /** Dimensiones reales de la imagen original en píxeles. */
  imageWidth: number;
  imageHeight: number;
  viewMode: PreviewViewMode;
  comparePercent: number;
  onComparePercentChange: (value: number) => void;
  isSampling?: boolean;
  onSample?: (point: NormalizedPoint) => void;
  activeTool?: CanvasTool;
  /** Tamaño del pincel en píxeles de la imagen original. */
  brushSize?: number;
  onRegionSelect?: (point: NormalizedPoint) => void;
  onStrokeCommit?: (tool: EditStrokeTool, points: NormalizedPoint[]) => void;
  /** Selección activa del lazo en coordenadas normalizadas. */
  lassoSelection?: NormalizedPoint[] | null;
  /** Se invoca una sola vez al cerrar un lazo válido con el puntero. */
  onLassoComplete?: (points: NormalizedPoint[]) => void;
  /** Muestra el resultado sin interpolación visual para conservar la paleta. */
  preservePaletteColors?: boolean;
  /** Cambia cuando una edición falla para descartar el trazo provisional. */
  resetSignal?: number;
  /** Verdadero mientras la solicitud vigente actualiza el resultado y su preview. */
  isProcessing?: boolean;
}

interface PointerSnapshot {
  clientX: number;
  clientY: number;
}

type Interaction =
  | {
      kind: "pan";
      pointerId: number;
      startX: number;
      startY: number;
      startOffsetX: number;
      startOffsetY: number;
    }
  | {
      kind: "stroke";
      pointerId: number;
      tool: EditStrokeTool;
      points: NormalizedPoint[];
      lastPreviewPoint: { x: number; y: number };
    }
  | { kind: "lasso"; pointerId: number; points: NormalizedPoint[] }
  | { kind: "divider"; pointerId: number };

interface StageMetrics {
  rect: DOMRect;
  layout: ImageLayout;
  stage: StageSize;
}

function previewPointFor(
  point: NormalizedPoint,
  width: number,
  height: number,
): { x: number; y: number } {
  return { x: point.x * width, y: point.y * height };
}

/**
 * Visor de comparación original/resultado con navegación y edición directa.
 *
 * El resultado se dibuja en un canvas a la resolución de la vista previa. Los
 * gestos (zoom, pan, selección de región, goma y restauración) trabajan en
 * coordenadas normalizadas de la imagen, por lo que son correctos en cualquier
 * nivel de zoom y desplazamiento. Los trazos se dibujan de forma provisional
 * en el canvas mientras se arrastra y se envían agrupados a Rust al soltar.
 */
export default function PreviewCompare({
  originalUrl,
  resultUrl,
  imageAspectRatio,
  imageWidth,
  imageHeight,
  viewMode,
  comparePercent,
  onComparePercentChange,
  isSampling = false,
  onSample,
  activeTool = "pan",
  brushSize = 24,
  onRegionSelect,
  onStrokeCommit,
  lassoSelection = null,
  onLassoComplete,
  preservePaletteColors = false,
  resetSignal = 0,
  isProcessing = false,
}: PreviewCompareProps) {
  const stageRef = useRef<HTMLDivElement>(null);
  const resultCanvasRef = useRef<HTMLCanvasElement>(null);
  const brushCursorRef = useRef<HTMLSpanElement>(null);
  const scratchCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const resultImageRef = useRef<HTMLImageElement | null>(null);
  const originalImageRef = useRef<HTMLImageElement | null>(null);
  const interactionRef = useRef<Interaction | null>(null);
  const pointerRef = useRef<PointerSnapshot | null>(null);

  const [stageSize, setStageSize] = useState<StageSize>({ width: 0, height: 0 });
  const [viewport, setViewport] = useState<ViewportState>(fitViewport);
  const [isPanning, setIsPanning] = useState(false);
  const [draftLasso, setDraftLasso] = useState<NormalizedPoint[] | null>(null);

  const viewportRef = useRef(viewport);
  viewportRef.current = viewport;
  const aspect = imageAspectRatio > 0 ? imageAspectRatio : 1;
  const aspectRef = useRef(aspect);
  aspectRef.current = aspect;

  const layout = computeImageLayout(stageSize, aspect, viewport);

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

  const redrawResultCanvas = useCallback(() => {
    const canvas = resultCanvasRef.current;
    const image = resultImageRef.current;
    if (!canvas || !image) return;
    const width = image.naturalWidth;
    const height = image.naturalHeight;
    if (!(width > 0 && height > 0)) return;
    if (canvas.width !== width) canvas.width = width;
    if (canvas.height !== height) canvas.height = height;
    const context = canvas.getContext("2d");
    if (!context) return;
    context.save();
    context.globalCompositeOperation = "source-over";
    context.clearRect(0, 0, width, height);
    context.drawImage(image, 0, 0, width, height);
    context.restore();
  }, []);

  useEffect(() => {
    let cancelled = false;
    const image = new Image();
    image.onload = () => {
      if (cancelled) return;
      resultImageRef.current = image;
      redrawResultCanvas();
    };
    image.onerror = () => {
      if (!cancelled) resultImageRef.current = null;
    };
    image.src = resultUrl;
    return () => {
      cancelled = true;
    };
  }, [resultUrl, redrawResultCanvas]);

  useEffect(() => {
    let cancelled = false;
    const image = new Image();
    image.onload = () => {
      if (!cancelled) originalImageRef.current = image;
    };
    image.onerror = () => {
      if (!cancelled) originalImageRef.current = null;
    };
    image.src = originalUrl;
    return () => {
      cancelled = true;
    };
  }, [originalUrl]);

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

  function getStageMetrics(): StageMetrics | null {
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

  function syncBrushCursor(snapshot: PointerSnapshot | null = pointerRef.current) {
    const cursor = brushCursorRef.current;
    if (!cursor) return;
    const isBrushTool = activeTool === "erase" || activeTool === "restore";
    if (
      !snapshot ||
      isSampling ||
      viewMode === "original" ||
      !isBrushTool
    ) {
      cursor.classList.remove("is-visible");
      return;
    }
    const metrics = getStageMetrics();
    if (!metrics) {
      cursor.classList.remove("is-visible");
      return;
    }
    const stageX = snapshot.clientX - metrics.rect.left;
    const stageY = snapshot.clientY - metrics.rect.top;
    const inside =
      stageX >= metrics.layout.left &&
      stageX <= metrics.layout.left + metrics.layout.width &&
      stageY >= metrics.layout.top &&
      stageY <= metrics.layout.top + metrics.layout.height;
    if (!inside) {
      cursor.classList.remove("is-visible");
      return;
    }
    const diameter = brushDiameterCss(
      brushSize,
      imageWidth,
      metrics.layout.width,
    );
    cursor.style.width = `${Math.max(2, diameter)}px`;
    cursor.style.height = `${Math.max(2, diameter)}px`;
    cursor.style.transform = `translate(${stageX}px, ${stageY}px) translate(-50%, -50%)`;
    cursor.classList.add("is-visible");
  }

  useEffect(() => {
    syncBrushCursor();
    // Sincroniza el círculo del pincel cuando cambia el zoom o la herramienta.
  }, [viewport, brushSize, activeTool, viewMode, isSampling, stageSize, imageWidth]);

  function getCanvasSize(): { width: number; height: number } | null {
    const canvas = resultCanvasRef.current;
    if (canvas && canvas.width > 0 && canvas.height > 0) {
      return { width: canvas.width, height: canvas.height };
    }
    const image = resultImageRef.current;
    if (image && image.naturalWidth > 0 && image.naturalHeight > 0) {
      return { width: image.naturalWidth, height: image.naturalHeight };
    }
    return null;
  }

  function strokeShapePath(
    context: CanvasRenderingContext2D,
    from: { x: number; y: number } | null,
    to: { x: number; y: number },
    radius: number,
  ) {
    context.beginPath();
    if (from) {
      context.moveTo(from.x, from.y);
      context.lineTo(to.x, to.y);
      context.stroke();
    } else {
      context.arc(to.x, to.y, radius, 0, Math.PI * 2);
      context.fill();
    }
  }

  function eraseStrokeOn(
    context: CanvasRenderingContext2D,
    from: { x: number; y: number } | null,
    to: { x: number; y: number },
    radius: number,
  ) {
    context.save();
    context.globalCompositeOperation = "destination-out";
    context.fillStyle = "#000";
    context.strokeStyle = "#000";
    context.lineCap = "round";
    context.lineJoin = "round";
    context.lineWidth = radius * 2;
    strokeShapePath(context, from, to, radius);
    context.restore();
  }

  function drawStrokeShape(
    tool: EditStrokeTool,
    from: { x: number; y: number } | null,
    to: { x: number; y: number },
  ) {
    const canvas = resultCanvasRef.current;
    const context = canvas?.getContext("2d");
    if (!canvas || !context) return;
    const radius = brushRadiusInPreview(brushSize, imageWidth, canvas.width);

    if (tool === "erase") {
      eraseStrokeOn(context, from, to, radius);
      return;
    }

    const original = originalImageRef.current;
    if (!original) return;
    // Restaurar: primero se limpia la zona del resultado y después se dibuja
    // el píxel original, de modo que la transparencia original también se ve
    // correctamente durante el trazo provisional.
    eraseStrokeOn(context, from, to, radius);
    let scratch = scratchCanvasRef.current;
    if (!scratch) {
      scratch = document.createElement("canvas");
      scratchCanvasRef.current = scratch;
    }
    if (scratch.width !== canvas.width) scratch.width = canvas.width;
    if (scratch.height !== canvas.height) scratch.height = canvas.height;
    const scratchContext = scratch.getContext("2d");
    if (!scratchContext) return;
    scratchContext.clearRect(0, 0, scratch.width, scratch.height);
    scratchContext.globalCompositeOperation = "source-over";
    scratchContext.fillStyle = "#fff";
    scratchContext.strokeStyle = "#fff";
    scratchContext.lineCap = "round";
    scratchContext.lineJoin = "round";
    scratchContext.lineWidth = radius * 2;
    strokeShapePath(scratchContext, from, to, radius);
    scratchContext.globalCompositeOperation = "source-in";
    scratchContext.drawImage(original, 0, 0, canvas.width, canvas.height);

    context.save();
    context.globalCompositeOperation = "source-over";
    context.drawImage(scratch, 0, 0);
    context.restore();
  }

  function changeZoomAtCenter(factor: number) {
    const metrics = getStageMetrics();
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

  function handleFit() {
    setViewport(fitViewport());
  }

  function updateDividerFromClientX(clientX: number) {
    const metrics = getStageMetrics();
    if (!metrics || !(metrics.layout.width > 0)) return;
    const sceneLeft = metrics.rect.left + metrics.layout.left;
    const percent = ((clientX - sceneLeft) / metrics.layout.width) * 100;
    onComparePercentChange(Math.min(100, Math.max(0, Math.round(percent))));
  }

  function startPan(
    event: ReactPointerEvent<HTMLDivElement>,
    stage: HTMLDivElement,
  ) {
    event.preventDefault();
    stage.setPointerCapture(event.pointerId);
    const current = viewportRef.current;
    interactionRef.current = {
      kind: "pan",
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      startOffsetX: current.offsetX,
      startOffsetY: current.offsetY,
    };
    setIsPanning(true);
  }

  function handleDividerPointerDown(event: ReactPointerEvent<HTMLSpanElement>) {
    if (event.button !== 0) return;
    const stage = stageRef.current;
    if (!stage) return;
    event.stopPropagation();
    event.preventDefault();
    stage.setPointerCapture(event.pointerId);
    interactionRef.current = { kind: "divider", pointerId: event.pointerId };
    updateDividerFromClientX(event.clientX);
  }

  function handlePointerDown(event: ReactPointerEvent<HTMLDivElement>) {
    const stage = stageRef.current;
    if (!stage) return;
    if ((event.target as HTMLElement).closest(".preview-zoom")) return;
    if (event.button !== 0 && event.button !== 1) return;
    const metrics = getStageMetrics();
    if (!metrics) return;
    const stageX = event.clientX - metrics.rect.left;
    const stageY = event.clientY - metrics.rect.top;

    if (event.button === 1) {
      startPan(event, stage);
      return;
    }

    if (isSampling && onSample) {
      const point = mapStagePointToImageNormalized(
        stageX,
        stageY,
        metrics.layout,
      );
      if (point) onSample(point);
      return;
    }

    if (activeTool === "pan") {
      startPan(event, stage);
      return;
    }

    if (activeTool === "region") {
      const point = mapStagePointToImageNormalized(
        stageX,
        stageY,
        metrics.layout,
      );
      if (point && onRegionSelect) onRegionSelect(point);
      return;
    }

    if (
      activeTool === "lasso" &&
      viewMode !== "original" &&
      onLassoComplete
    ) {
      const point = mapStagePointToImageNormalized(
        stageX,
        stageY,
        metrics.layout,
      );
      if (!point) return;
      event.preventDefault();
      stage.setPointerCapture(event.pointerId);
      const points = beginLasso(point);
      interactionRef.current = {
        kind: "lasso",
        pointerId: event.pointerId,
        points,
      };
      setDraftLasso(points);
      return;
    }

    if (
      (activeTool === "erase" || activeTool === "restore") &&
      viewMode !== "original" &&
      onStrokeCommit
    ) {
      const point = mapStagePointToImageNormalized(
        stageX,
        stageY,
        metrics.layout,
      );
      const canvasSize = getCanvasSize();
      if (!point || !canvasSize) return;
      const previewPoint = previewPointFor(
        point,
        canvasSize.width,
        canvasSize.height,
      );
      event.preventDefault();
      stage.setPointerCapture(event.pointerId);
      interactionRef.current = {
        kind: "stroke",
        pointerId: event.pointerId,
        tool: activeTool,
        points: [point],
        lastPreviewPoint: previewPoint,
      };
      drawStrokeShape(activeTool, null, previewPoint);
    }
  }

  function handlePointerMove(event: ReactPointerEvent<HTMLDivElement>) {
    pointerRef.current = { clientX: event.clientX, clientY: event.clientY };
    syncBrushCursor();

    const interaction = interactionRef.current;
    if (!interaction) return;

    if (interaction.kind === "divider") {
      updateDividerFromClientX(event.clientX);
      return;
    }

    const metrics = getStageMetrics();
    if (!metrics) return;

    if (interaction.kind === "pan") {
      const current = viewportRef.current;
      setViewport(
        clampViewport(metrics.stage, aspectRef.current, {
          zoom: current.zoom,
          offsetX:
            interaction.startOffsetX + (event.clientX - interaction.startX),
          offsetY:
            interaction.startOffsetY + (event.clientY - interaction.startY),
        }),
      );
      return;
    }

    const stageX = event.clientX - metrics.rect.left;
    const stageY = event.clientY - metrics.rect.top;
    const point = clampStagePointToImageNormalized(
      stageX,
      stageY,
      metrics.layout,
    );

    if (interaction.kind === "lasso") {
      const next = appendLassoPoint(
        interaction.points,
        point,
        imageWidth,
        imageHeight,
      );
      if (next !== interaction.points) {
        interaction.points = next;
        setDraftLasso(next);
      }
      return;
    }

    const last = interaction.points[interaction.points.length - 1];
    const distancePx = Math.hypot(
      (point.x - last.x) * imageWidth,
      (point.y - last.y) * imageHeight,
    );
    if (distancePx < 0.5) return;
    const canvasSize = getCanvasSize();
    if (!canvasSize) return;
    const previewPoint = previewPointFor(
      point,
      canvasSize.width,
      canvasSize.height,
    );
    drawStrokeShape(interaction.tool, interaction.lastPreviewPoint, previewPoint);
    interaction.lastPreviewPoint = previewPoint;
    interaction.points.push(point);
  }

  function finishInteraction(
    event: ReactPointerEvent<HTMLDivElement>,
    cancelled: boolean,
  ) {
    const interaction = interactionRef.current;
    if (!interaction) return;
    const stage = stageRef.current;
    if (stage?.hasPointerCapture(event.pointerId)) {
      stage.releasePointerCapture(event.pointerId);
    }
    interactionRef.current = null;
    if (interaction.kind === "pan") {
      setIsPanning(false);
      return;
    }
    if (interaction.kind === "stroke") {
      if (cancelled) {
        redrawResultCanvas();
        return;
      }
      onStrokeCommit?.(interaction.tool, interaction.points);
      return;
    }
    if (interaction.kind === "lasso") {
      if (cancelled) {
        setDraftLasso(null);
        return;
      }
      const metrics = getStageMetrics();
      let points = interaction.points;
      if (metrics) {
        const point = clampStagePointToImageNormalized(
          event.clientX - metrics.rect.left,
          event.clientY - metrics.rect.top,
          metrics.layout,
        );
        points = appendLassoPoint(points, point, imageWidth, imageHeight);
      }
      const polygon = finishLasso(points);
      setDraftLasso(null);
      if (polygon) {
        onLassoComplete?.(polygon);
      }
    }
  }

  function handlePointerLeave() {
    if (interactionRef.current) return;
    pointerRef.current = null;
    syncBrushCursor(null);
  }

  useEffect(() => {
    if (viewMode !== "original") {
      redrawResultCanvas();
    }
  }, [viewMode, redrawResultCanvas, resetSignal]);

  const sceneLayout = layout ?? { left: 0, top: 0, width: 0, height: 0 };
  const showOriginal = viewMode === "compare" || viewMode === "original";
  const isBrushTool = activeTool === "erase" || activeTool === "restore";
  const lassoPoints = draftLasso ?? lassoSelection;
  const lassoPointsAttribute = lassoPoints
    ? lassoPoints
        .map(
          (point) =>
            `${(point.x * sceneLayout.width).toFixed(2)},${(point.y * sceneLayout.height).toFixed(2)}`,
        )
        .join(" ")
    : "";
  const stageClassName = [
    "preview-compare",
    "checkerboard",
    isSampling ? "is-sampling" : "",
    !isSampling && activeTool === "pan" ? "is-pan-tool" : "",
    isPanning ? "is-panning" : "",
    !isSampling && activeTool === "region" ? "is-region-tool" : "",
    !isSampling && activeTool === "lasso" ? "is-lasso-tool" : "",
    !isSampling && isBrushTool ? "is-brush-tool" : "",
  ]
    .filter(Boolean)
    .join(" ");

  const toolHint = isSampling
    ? "Haz clic sobre la imagen para tomar el color de fondo"
    : activeTool === "region"
      ? "Haz clic sobre una zona cerrada para hacerla transparente"
      : activeTool === "lasso"
        ? draftLasso && draftLasso.length > 1
          ? "Suelta para cerrar la selección"
          : "Dibuja un lazo alrededor de la zona; suelta para cerrarlo"
        : activeTool === "erase"
          ? "Pinta sobre la imagen para borrar; suelta para aplicar"
          : activeTool === "restore"
            ? "Pinta para recuperar los píxeles originales"
            : viewport.zoom > 1
              ? "Arrastra para desplazar la imagen"
              : null;

  const singleLabel =
    viewMode === "original"
      ? "Original"
      : viewMode === "result"
        ? "Resultado"
        : null;

  return (
    <div className="preview-compare-wrap">
      <div
        ref={stageRef}
        className={stageClassName}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={(event) => finishInteraction(event, false)}
        onPointerCancel={(event) => finishInteraction(event, true)}
        onPointerLeave={handlePointerLeave}
      >
        <div
          className="preview-scene"
          style={{
            left: `${sceneLayout.left}px`,
            top: `${sceneLayout.top}px`,
            width: `${sceneLayout.width}px`,
            height: `${sceneLayout.height}px`,
          }}
        >
          <canvas
            ref={resultCanvasRef}
            className="preview-compare__canvas"
            role="img"
            aria-label="Resultado procesado"
            hidden={viewMode === "original"}
            style={
              preservePaletteColors ? { imageRendering: "pixelated" } : undefined
            }
          />
          {showOriginal && (
            <img
              className="preview-compare__image preview-compare__image--original"
              src={originalUrl}
              alt="Imagen original"
              draggable={false}
              style={
                viewMode === "compare"
                  ? { clipPath: `inset(0 ${100 - comparePercent}% 0 0)` }
                  : undefined
              }
            />
          )}
          {lassoPoints && lassoPoints.length > 1 && (
            <svg
              className="preview-lasso"
              viewBox={`0 0 ${Math.max(1, sceneLayout.width)} ${Math.max(1, sceneLayout.height)}`}
              preserveAspectRatio="none"
              aria-hidden="true"
            >
              {draftLasso ? (
                <polyline
                  className="preview-lasso__shape preview-lasso__shape--draft"
                  points={lassoPointsAttribute}
                />
              ) : (
                <polygon
                  className="preview-lasso__shape"
                  points={lassoPointsAttribute}
                />
              )}
            </svg>
          )}
          {viewMode === "compare" && (
            <div
              className="preview-compare__divider"
              style={{ left: `${comparePercent}%` }}
              aria-hidden="true"
            >
              <span
                className="preview-compare__handle"
                onPointerDown={handleDividerPointerDown}
              />
            </div>
          )}
        </div>

        {viewMode === "compare" && (
          <>
            <span className="preview-compare__label preview-compare__label--left">
              Original
            </span>
            <span className="preview-compare__label preview-compare__label--right">
              Resultado
            </span>
          </>
        )}

        {singleLabel && (
          <span
            className={`preview-compare__label ${
              viewMode === "original"
                ? "preview-compare__label--left"
                : "preview-compare__label--right"
            }`}
          >
            {singleLabel}
          </span>
        )}

        {toolHint && (
          <div className="preview-compare__hint" role="status">
            {toolHint}
          </div>
        )}

        <span
          ref={brushCursorRef}
          className={`preview-brush-cursor${
            activeTool === "restore" ? " is-restore" : ""
          }`}
          aria-hidden="true"
        />

        <div
          className="preview-zoom"
          role="group"
          aria-label="Zoom del visor"
          onPointerDown={(event) => event.stopPropagation()}
        >
          <button
            type="button"
            className="preview-zoom__button"
            aria-label="Alejar"
            title="Alejar"
            disabled={viewport.zoom <= ZOOM_MIN}
            onClick={() => changeZoomAtCenter(1 / ZOOM_BUTTON_STEP)}
          >
            <ZoomOut size={14} aria-hidden="true" />
          </button>
          <output className="preview-zoom__value" aria-live="polite">
            {zoomPercent(viewport.zoom)}%
          </output>
          <button
            type="button"
            className="preview-zoom__button"
            aria-label="Acercar"
            title="Acercar"
            disabled={viewport.zoom >= ZOOM_MAX}
            onClick={() => changeZoomAtCenter(ZOOM_BUTTON_STEP)}
          >
            <ZoomIn size={14} aria-hidden="true" />
          </button>
          <button
            type="button"
            className="preview-zoom__fit"
            onClick={handleFit}
            disabled={
              viewport.zoom <= ZOOM_MIN &&
              viewport.offsetX === 0 &&
              viewport.offsetY === 0
            }
          >
            Ajustar
          </button>
        </div>
      </div>

      <div className="preview-processing" role="status" aria-live="polite">
        {isProcessing && (
          <>
            <LoaderCircle
              size={15}
              className="preview-processing__icon"
              aria-hidden="true"
            />
            <span>Procesando imagen…</span>
          </>
        )}
      </div>

      {viewMode === "compare" && (
        <div className="preview-compare__control">
          <label className="field__label" htmlFor="compare-range">
            Posición del comparador
          </label>
          <input
            id="compare-range"
            className="slider"
            type="range"
            min={0}
            max={100}
            step={1}
            value={comparePercent}
            aria-valuetext={`${comparePercent}% de la vista muestra la imagen original`}
            onChange={(event) => onComparePercentChange(Number(event.target.value))}
          />
        </div>
      )}
    </div>
  );
}
