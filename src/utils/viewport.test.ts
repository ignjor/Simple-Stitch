import { describe, expect, it } from "vitest";

import {
  brushDiameterCss,
  brushRadiusInPreview,
  clampStagePointToImageNormalized,
  clampViewport,
  computeImageLayout,
  fitViewport,
  mapPointerToViewportNormalized,
  mapStagePointToImageNormalized,
  panViewport,
  zoomPercent,
  zoomViewportAtPoint,
} from "./viewport";

const stage = { width: 400, height: 300 };

describe("visor con zoom y desplazamiento", () => {
  it("ajusta la imagen al escenario conservando la proporción", () => {
    const layout = computeImageLayout(stage, 1, fitViewport());
    expect(layout).toEqual({ left: 50, top: 0, width: 300, height: 300 });

    const wide = computeImageLayout(stage, 2, fitViewport());
    expect(wide).toEqual({ left: 0, top: 50, width: 400, height: 200 });
  });

  it("mapea el puntero a coordenadas reales con zoom y desplazamiento", () => {
    const viewport = { zoom: 2, offsetX: -60, offsetY: 40 };
    const layout = computeImageLayout(stage, 1, viewport);
    expect(layout).not.toBeNull();
    if (!layout) return;

    // Con zoom 2 y este escenario, la imagen mide 600x600 y su origen está en
    // (400 - 600)/2 - 60 = -160, (300 - 600)/2 + 40 = -110.
    expect(layout.left).toBeCloseTo(-160);
    expect(layout.top).toBeCloseTo(-110);
    expect(layout.width).toBeCloseTo(600);
    expect(layout.height).toBeCloseTo(600);

    const point = mapStagePointToImageNormalized(140, 190, layout);
    expect(point?.x).toBeCloseTo(0.5);
    expect(point?.y).toBeCloseTo(0.5);

    const pointer = mapPointerToViewportNormalized(
      100 + 140,
      20 + 190,
      { left: 100, top: 20, width: 400, height: 300 },
      layout,
    );
    expect(pointer?.x).toBeCloseTo(0.5);
    expect(pointer?.y).toBeCloseTo(0.5);

    expect(mapStagePointToImageNormalized(-200, 190, layout)).toBeNull();
    expect(clampStagePointToImageNormalized(-200, 190, layout)).toEqual({ x: 0, y: 0.5 });
  });

  it("mantiene el punto bajo el cursor al cambiar el zoom", () => {
    const start = fitViewport();
    const anchor = mapStagePointToImageNormalized(
      300,
      100,
      computeImageLayout(stage, 1, start)!,
    );
    expect(anchor).not.toBeNull();
    if (!anchor) return;

    const zoomed = zoomViewportAtPoint(stage, 1, start, 3, 300, 100);
    expect(zoomed.zoom).toBe(3);
    const layout = computeImageLayout(stage, 1, zoomed);
    expect(layout).not.toBeNull();
    if (!layout) return;
    const after = mapStagePointToImageNormalized(300, 100, layout);
    expect(after?.x).toBeCloseTo(anchor.x, 5);
    expect(after?.y).toBeCloseTo(anchor.y, 5);
  });

  it("centra al ampliar sobre el centro y limita el desplazamiento", () => {
    const center = zoomViewportAtPoint(stage, 1, fitViewport(), 2, 200, 150);
    expect(center.zoom).toBe(2);
    expect(center.offsetX).toBeCloseTo(0);
    expect(center.offsetY).toBeCloseTo(0);

    const clamped = clampViewport(stage, 1, {
      zoom: 2,
      offsetX: 9999,
      offsetY: -9999,
    });
    // Imagen de 600x600 en escenario 400x300: margen máximo (100, 150).
    expect(clamped.offsetX).toBeCloseTo(100);
    expect(clamped.offsetY).toBeCloseTo(-150);

    const panned = panViewport(stage, 1, center, 40, -30);
    expect(panned.offsetX).toBeCloseTo(40);
    expect(panned.offsetY).toBeCloseTo(-30);

    const fit = clampViewport(stage, 1, { zoom: 1, offsetX: 50, offsetY: 50 });
    expect(fit).toEqual({ zoom: 1, offsetX: 0, offsetY: 0 });
  });

  it("limita el zoom al rango permitido y muestra el porcentaje", () => {
    expect(zoomViewportAtPoint(stage, 1, fitViewport(), 0.2, 200, 150).zoom).toBe(1);
    expect(zoomViewportAtPoint(stage, 1, fitViewport(), 50, 200, 150).zoom).toBe(8);
    expect(zoomPercent(1)).toBe(100);
    expect(zoomPercent(1.5)).toBe(150);
    expect(zoomPercent(8)).toBe(800);
  });

  it("escala el pincel con el tamaño mostrado y con la vista previa", () => {
    expect(brushDiameterCss(20, 1000, 500)).toBeCloseTo(10);
    expect(brushDiameterCss(20, 1000, 1000)).toBeCloseTo(20);
    expect(brushRadiusInPreview(40, 4000, 1000)).toBeCloseTo(5);
  });
});
