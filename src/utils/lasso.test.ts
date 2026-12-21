import { describe, expect, it } from "vitest";

import {
  appendLassoPoint,
  beginLasso,
  finishLasso,
  isValidLassoPolygon,
  lassoPolygonArea,
} from "./lasso";
import { computeImageLayout, mapPointerToViewportNormalized } from "./viewport";

describe("lazo de selección libre", () => {
  it("inicia el lazo con el primer punto y agrupa puntos con distancia mínima", () => {
    const start = beginLasso({ x: 0.2, y: 0.3 });
    expect(start).toEqual([{ x: 0.2, y: 0.3 }]);

    const tooClose = appendLassoPoint(start, { x: 0.2001, y: 0.3 }, 400, 300);
    expect(tooClose).toBe(start);

    const moved = appendLassoPoint(start, { x: 0.25, y: 0.3 }, 400, 300);
    expect(moved).not.toBe(start);
    expect(moved).toHaveLength(2);
    expect(moved[1]).toEqual({ x: 0.25, y: 0.3 });
  });

  it("cierra solo polígonos válidos y descarta clics sin recorrido", () => {
    expect(finishLasso([{ x: 0, y: 0 }, { x: 1, y: 0 }])).toBeNull();
    expect(
      finishLasso([
        { x: 0, y: 0 },
        { x: 0.5, y: 0 },
        { x: 1, y: 0 },
      ]),
    ).toBeNull();

    const polygon = [
      { x: 0.1, y: 0.1 },
      { x: 0.9, y: 0.1 },
      { x: 0.5, y: 0.8 },
    ];
    const closed = finishLasso(polygon);
    expect(closed).toEqual(polygon);
    expect(closed).not.toBe(polygon);
    expect(isValidLassoPolygon(polygon)).toBe(true);
    expect(lassoPolygonArea(polygon)).toBeCloseTo(0.28);
  });

  it("reemplaza un lazo anterior conservando el nuevo polígono cerrado", () => {
    const previous = [
      { x: 0, y: 0 },
      { x: 1, y: 0 },
      { x: 1, y: 1 },
    ];
    const next = [
      { x: 0.2, y: 0.2 },
      { x: 0.8, y: 0.2 },
      { x: 0.8, y: 0.8 },
      { x: 0.2, y: 0.8 },
    ];
    const active = finishLasso(next) ?? previous;
    expect(active).toEqual(next);
    expect(isValidLassoPolygon(active)).toBe(true);
  });

  it("mapea puntos del lazo a coordenadas reales con zoom y desplazamiento", () => {
    const stage = { width: 400, height: 300 };
    const stageRect = { left: 100, top: 20, width: 400, height: 300 };
    const viewport = { zoom: 2, offsetX: -60, offsetY: 40 };
    const layout = computeImageLayout(stage, 1, viewport);
    expect(layout).not.toBeNull();
    if (!layout) return;

    const center = mapPointerToViewportNormalized(
      stageRect.left + 140,
      stageRect.top + 190,
      stageRect,
      layout,
    );
    const topLeft = mapPointerToViewportNormalized(
      stageRect.left + 140 - 150,
      stageRect.top + 190 - 150,
      stageRect,
      layout,
    );
    expect(center?.x).toBeCloseTo(0.5);
    expect(center?.y).toBeCloseTo(0.5);
    expect(topLeft).not.toBeNull();
    if (!center || !topLeft) return;

    const polygon = finishLasso([
      topLeft,
      { x: center.x + 0.25, y: topLeft.y },
      { x: center.x, y: center.y + 0.25 },
    ]);
    expect(polygon).not.toBeNull();
    expect(isValidLassoPolygon(polygon)).toBe(true);
  });
});
