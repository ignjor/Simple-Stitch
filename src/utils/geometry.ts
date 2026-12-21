export interface DesignSize {
  widthMm: number;
  heightMm: number;
}

export interface NormalizedPoint {
  x: number;
  y: number;
}

export interface Rectangle {
  left: number;
  top: number;
  width: number;
  height: number;
}

export function roundToTenth(value: number): number {
  return Math.round(value * 10) / 10;
}

/**
 * Ajusta inicialmente la imagen dentro del área útil conservando la proporción.
 *
 * Se usa únicamente la relación de aspecto en píxeles; no se asume ninguna
 * resolución física (DPI). El resultado se redondea hacia abajo a 0,1 mm para
 * no superar el área por redondeo.
 */
export function fitImageWithinArea(
  imageWidthPx: number,
  imageHeightPx: number,
  areaWidthMm: number,
  areaHeightMm: number,
): DesignSize {
  if (
    !(imageWidthPx > 0) ||
    !(imageHeightPx > 0) ||
    !(areaWidthMm > 0) ||
    !(areaHeightMm > 0)
  ) {
    return { widthMm: 0, heightMm: 0 };
  }
  const scale = Math.min(areaWidthMm / imageWidthPx, areaHeightMm / imageHeightPx);
  const floorToTenth = (value: number) => Math.floor(value * 10 + 1e-6) / 10;
  return {
    widthMm: floorToTenth(imageWidthPx * scale),
    heightMm: floorToTenth(imageHeightPx * scale),
  };
}

export function imageAspectFromPixels(widthPx: number, heightPx: number): number {
  if (!(widthPx > 0) || !(heightPx > 0)) return 1;
  return widthPx / heightPx;
}

/** Calcula el alto a partir del ancho manteniendo la proporción. */
export function designFromWidth(widthMm: number, imageAspect: number): DesignSize {
  const safeWidth = Math.max(0.1, widthMm);
  return {
    widthMm: roundToTenth(safeWidth),
    heightMm: Math.max(0.1, roundToTenth(safeWidth / imageAspect)),
  };
}

/** Calcula el ancho a partir del alto manteniendo la proporción. */
export function designFromHeight(heightMm: number, imageAspect: number): DesignSize {
  const safeHeight = Math.max(0.1, heightMm);
  return {
    widthMm: Math.max(0.1, roundToTenth(safeHeight * imageAspect)),
    heightMm: roundToTenth(safeHeight),
  };
}

/** Comprueba si el diseño excede el área útil por ancho o por alto. */
export function isDesignOverArea(
  design: DesignSize | null,
  areaWidthMm: number,
  areaHeightMm: number,
): boolean {
  if (!design) return false;
  return (
    design.widthMm > areaWidthMm + 0.001 || design.heightMm > areaHeightMm + 0.001
  );
}

/**
 * Convierte un puntero (coordenadas de cliente) en coordenadas normalizadas
 * 0..1 sobre la imagen mostrada con `object-fit: contain`.
 *
 * Devuelve `null` si el puntero está fuera del rectángulo real de la imagen.
 */
export function mapPointerToImageNormalized(
  clientX: number,
  clientY: number,
  container: Rectangle,
  imageAspectRatio: number,
): NormalizedPoint | null {
  if (
    container.width <= 0 ||
    container.height <= 0 ||
    !(imageAspectRatio > 0) ||
    !Number.isFinite(imageAspectRatio)
  ) {
    return null;
  }

  const containerAspect = container.width / container.height;
  let renderedWidth: number;
  let renderedHeight: number;
  if (imageAspectRatio > containerAspect) {
    renderedWidth = container.width;
    renderedHeight = container.width / imageAspectRatio;
  } else {
    renderedHeight = container.height;
    renderedWidth = container.height * imageAspectRatio;
  }

  const renderedLeft = container.left + (container.width - renderedWidth) / 2;
  const renderedTop = container.top + (container.height - renderedHeight) / 2;

  const relativeX = (clientX - renderedLeft) / renderedWidth;
  const relativeY = (clientY - renderedTop) / renderedHeight;
  if (relativeX < 0 || relativeX > 1 || relativeY < 0 || relativeY > 1) {
    return null;
  }
  return { x: relativeX, y: relativeY };
}
