import type { NormalizedPoint } from "./geometry";

/** Puntos mínimos para considerar un lazo como polígono válido. */
export const LASSO_MIN_POINTS = 3;

/** Separación mínima en píxeles originales entre puntos capturados. */
export const LASSO_MIN_POINT_DISTANCE_PX = 1;

/** Inicia un borrador de lazo con el primer punto pulsado. */
export function beginLasso(point: NormalizedPoint): NormalizedPoint[] {
  return [{ x: point.x, y: point.y }];
}

/**
 * Añade un punto al lazo solo si se ha movido lo suficiente en píxeles
 * originales. Devuelve el mismo array cuando el punto se descarta, para evitar
 * actualizaciones innecesarias durante el gesto.
 */
export function appendLassoPoint(
  points: NormalizedPoint[],
  point: NormalizedPoint,
  imageWidth: number,
  imageHeight: number,
  minimumDistancePx: number = LASSO_MIN_POINT_DISTANCE_PX,
): NormalizedPoint[] {
  const last = points[points.length - 1];
  if (!last) return [point];
  const distance = Math.hypot(
    (point.x - last.x) * imageWidth,
    (point.y - last.y) * imageHeight,
  );
  if (distance < minimumDistancePx) return points;
  return [...points, { x: point.x, y: point.y }];
}

/** Área absoluta del polígono en coordenadas normalizadas (shoelace). */
export function lassoPolygonArea(points: NormalizedPoint[]): number {
  if (points.length < LASSO_MIN_POINTS) return 0;
  let sum = 0;
  for (let index = 0; index < points.length; index += 1) {
    const current = points[index];
    const next = points[(index + 1) % points.length];
    sum += current.x * next.y - next.x * current.y;
  }
  return Math.abs(sum) / 2;
}

/** Un lazo es válido si tiene al menos tres puntos y área no nula. */
export function isValidLassoPolygon(
  points: NormalizedPoint[] | null | undefined,
): points is NormalizedPoint[] {
  return (
    !!points &&
    points.length >= LASSO_MIN_POINTS &&
    lassoPolygonArea(points) > 1e-10
  );
}

/**
 * Cierra el gesto del lazo. Devuelve una copia del polígono si es válido o
 * null si debe descartarse (por ejemplo, un clic sin recorrido).
 */
export function finishLasso(
  points: NormalizedPoint[],
): NormalizedPoint[] | null {
  if (!isValidLassoPolygon(points)) return null;
  return points.map((point) => ({ x: point.x, y: point.y }));
}
