import { describe, expect, it } from "vitest";

import {
  designFromHeight,
  designFromWidth,
  fitImageWithinArea,
  imageAspectFromPixels,
  isDesignOverArea,
  mapPointerToImageNormalized,
} from "./geometry";

describe("geometría de colocación", () => {
  it("ajusta la imagen al área útil conservando la proporción", () => {
    expect(fitImageWithinArea(400, 200, 100, 100)).toEqual({
      widthMm: 100,
      heightMm: 50,
    });
    expect(fitImageWithinArea(200, 400, 100, 100)).toEqual({
      widthMm: 50,
      heightMm: 100,
    });
    expect(fitImageWithinArea(100, 300, 130, 180).heightMm).toBeLessThanOrEqual(180);
  });

  it("recalcula la otra dimensión sin deformar la imagen", () => {
    const aspect = imageAspectFromPixels(400, 200);
    const fromWidth = designFromWidth(80, aspect);
    expect(fromWidth).toEqual({ widthMm: 80, heightMm: 40 });

    const fromHeight = designFromHeight(40, aspect);
    expect(fromHeight).toEqual({ widthMm: 80, heightMm: 40 });
  });

  it("advierte cuando el diseño supera el área útil", () => {
    expect(isDesignOverArea({ widthMm: 100, heightMm: 50 }, 100, 100)).toBe(false);
    expect(isDesignOverArea({ widthMm: 101, heightMm: 50 }, 100, 100)).toBe(true);
    expect(isDesignOverArea({ widthMm: 100, heightMm: 101 }, 100, 100)).toBe(true);
    expect(isDesignOverArea(null, 100, 100)).toBe(false);
  });

  it("mapea el puntero al rectángulo real de la imagen con object-fit contain", () => {
    const squareContainer = { left: 0, top: 0, width: 200, height: 200 };

    expect(
      mapPointerToImageNormalized(100, 100, squareContainer, 1),
    ).toEqual({ x: 0.5, y: 0.5 });

    const widePoint = mapPointerToImageNormalized(100, 100, squareContainer, 2);
    expect(widePoint?.x).toBeCloseTo(0.5);
    expect(widePoint?.y).toBeCloseTo(0.5);

    expect(mapPointerToImageNormalized(100, 10, squareContainer, 2)).toBeNull();
  });
});
