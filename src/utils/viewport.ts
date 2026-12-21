import type { NormalizedPoint, Rectangle } from "./geometry";

/**
 * Estado de navegación del visor de imagen.
 *
 * `zoom` es relativo al encuadre ajustado (1 = la imagen encaja completa en el
 * escenario). `offsetX`/`offsetY` son el desplazamiento en píxeles CSS respecto
 * al centro; solo tienen efecto cuando la imagen ampliada supera al escenario.
 * El zoom no cambia la resolución de la imagen ni dispara procesamiento.
 */
export interface ViewportState {
  zoom: number;
  offsetX: number;
  offsetY: number;
}

export interface StageSize {
  width: number;
  height: number;
}

/** Rectángulo de la imagen mostrada, en coordenadas relativas al escenario. */
export interface ImageLayout {
  left: number;
  top: number;
  width: number;
  height: number;
}

export const ZOOM_MIN = 1;
export const ZOOM_MAX = 8;
export const ZOOM_BUTTON_STEP = 1.25;
export const ZOOM_WHEEL_FACTOR = 1.1;

export function fitViewport(): ViewportState {
  return { zoom: ZOOM_MIN, offsetX: 0, offsetY: 0 };
}

export function clampZoom(zoom: number): number {
  if (!Number.isFinite(zoom)) return ZOOM_MIN;
  return Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, zoom));
}

function containLayout(
  stage: StageSize,
  imageAspectRatio: number,
): ImageLayout | null {
  if (
    !(stage.width > 0) ||
    !(stage.height > 0) ||
    !(imageAspectRatio > 0) ||
    !Number.isFinite(imageAspectRatio)
  ) {
    return null;
  }
  const stageAspect = stage.width / stage.height;
  let width: number;
  let height: number;
  if (imageAspectRatio > stageAspect) {
    width = stage.width;
    height = stage.width / imageAspectRatio;
  } else {
    height = stage.height;
    width = stage.height * imageAspectRatio;
  }
  return {
    left: (stage.width - width) / 2,
    top: (stage.height - height) / 2,
    width,
    height,
  };
}

/**
 * Limita el desplazamiento para que la imagen ampliada no pueda salir por
 * completo del escenario. Si en un eje la imagen cabe entera, se centra.
 */
export function clampViewport(
  stage: StageSize,
  imageAspectRatio: number,
  viewport: ViewportState,
): ViewportState {
  const base = containLayout(stage, imageAspectRatio);
  const zoom = clampZoom(viewport.zoom);
  if (!base) {
    return { zoom, offsetX: 0, offsetY: 0 };
  }
  const displayWidth = base.width * zoom;
  const displayHeight = base.height * zoom;
  const maxX = Math.max(0, (displayWidth - stage.width) / 2);
  const maxY = Math.max(0, (displayHeight - stage.height) / 2);
  return {
    zoom,
    offsetX: maxX === 0 ? 0 : Math.min(maxX, Math.max(-maxX, viewport.offsetX)),
    offsetY: maxY === 0 ? 0 : Math.min(maxY, Math.max(-maxY, viewport.offsetY)),
  };
}

/** Calcula el rectángulo visible de la imagen para el escenario y el visor. */
export function computeImageLayout(
  stage: StageSize,
  imageAspectRatio: number,
  viewport: ViewportState,
): ImageLayout | null {
  const base = containLayout(stage, imageAspectRatio);
  if (!base) return null;
  const clamped = clampViewport(stage, imageAspectRatio, viewport);
  const width = base.width * clamped.zoom;
  const height = base.height * clamped.zoom;
  return {
    left: (stage.width - width) / 2 + clamped.offsetX,
    top: (stage.height - height) / 2 + clamped.offsetY,
    width,
    height,
  };
}

/**
 * Convierte un punto del escenario (coordenadas locales CSS) en coordenadas
 * normalizadas de la imagen. Devuelve `null` si está fuera del rectángulo.
 */
export function mapStagePointToImageNormalized(
  stageX: number,
  stageY: number,
  layout: ImageLayout,
): NormalizedPoint | null {
  if (!(layout.width > 0) || !(layout.height > 0)) return null;
  const x = (stageX - layout.left) / layout.width;
  const y = (stageY - layout.top) / layout.height;
  if (x < 0 || x > 1 || y < 0 || y > 1) return null;
  return { x, y };
}

/**
 * Igual que `mapStagePointToImageNormalized`, pero acota el resultado a 0..1
 * para que los trazos puedan llegar al borde de la imagen sin cortarse.
 */
export function clampStagePointToImageNormalized(
  stageX: number,
  stageY: number,
  layout: ImageLayout,
): NormalizedPoint {
  if (!(layout.width > 0) || !(layout.height > 0)) return { x: 0, y: 0 };
  return {
    x: Math.min(1, Math.max(0, (stageX - layout.left) / layout.width)),
    y: Math.min(1, Math.max(0, (stageY - layout.top) / layout.height)),
  };
}

/** Convierte un puntero en coordenadas de cliente a un punto normalizado. */
export function mapPointerToViewportNormalized(
  clientX: number,
  clientY: number,
  stage: Rectangle,
  layout: ImageLayout,
): NormalizedPoint | null {
  return mapStagePointToImageNormalized(
    clientX - stage.left,
    clientY - stage.top,
    layout,
  );
}

/** Convierte un puntero en coordenadas de cliente a un punto acotado 0..1. */
export function clampPointerToViewportNormalized(
  clientX: number,
  clientY: number,
  stage: Rectangle,
  layout: ImageLayout,
): NormalizedPoint {
  return clampStagePointToImageNormalized(
    clientX - stage.left,
    clientY - stage.top,
    layout,
  );
}

/**
 * Cambia el zoom manteniendo fijo bajo el cursor el punto de la imagen que
 * estaba en `(stageX, stageY)` (coordenadas locales del escenario).
 */
export function zoomViewportAtPoint(
  stage: StageSize,
  imageAspectRatio: number,
  viewport: ViewportState,
  targetZoom: number,
  stageX: number,
  stageY: number,
): ViewportState {
  const base = containLayout(stage, imageAspectRatio);
  const nextZoom = clampZoom(targetZoom);
  if (!base) {
    return { zoom: nextZoom, offsetX: 0, offsetY: 0 };
  }
  const currentLayout = computeImageLayout(stage, imageAspectRatio, viewport);
  if (!currentLayout) {
    return { zoom: nextZoom, offsetX: 0, offsetY: 0 };
  }
  const anchor = clampStagePointToImageNormalized(stageX, stageY, currentLayout);
  const displayWidth = base.width * nextZoom;
  const displayHeight = base.height * nextZoom;
  const offsetX =
    stageX - anchor.x * displayWidth - (stage.width - displayWidth) / 2;
  const offsetY =
    stageY - anchor.y * displayHeight - (stage.height - displayHeight) / 2;
  return clampViewport(stage, imageAspectRatio, {
    zoom: nextZoom,
    offsetX,
    offsetY,
  });
}

/** Desplaza la imagen ampliada una cantidad en píxeles CSS, con límites. */
export function panViewport(
  stage: StageSize,
  imageAspectRatio: number,
  viewport: ViewportState,
  deltaX: number,
  deltaY: number,
): ViewportState {
  return clampViewport(stage, imageAspectRatio, {
    zoom: viewport.zoom,
    offsetX: viewport.offsetX + deltaX,
    offsetY: viewport.offsetY + deltaY,
  });
}

/** Convierte el zoom a porcentaje legible relativo al encuadre ajustado. */
export function zoomPercent(zoom: number): number {
  return Math.round(clampZoom(zoom) * 100);
}

/** Diámetro visual del pincel en píxeles CSS de la imagen mostrada. */
export function brushDiameterCss(
  brushSizePx: number,
  imageWidthPx: number,
  displayedWidthCss: number,
): number {
  if (!(imageWidthPx > 0) || !(displayedWidthCss > 0)) return 0;
  return (Math.max(1, brushSizePx) * displayedWidthCss) / imageWidthPx;
}

/** Radio del pincel en píxeles del bitmap de vista previa (canvas). */
export function brushRadiusInPreview(
  brushSizePx: number,
  imageWidthPx: number,
  previewWidthPx: number,
): number {
  if (!(imageWidthPx > 0) || !(previewWidthPx > 0)) return 0.5;
  return Math.max(
    0.5,
    (Math.max(1, brushSizePx) * previewWidthPx) / imageWidthPx / 2,
  );
}
