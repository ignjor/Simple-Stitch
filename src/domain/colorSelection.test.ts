import { describe, expect, it } from "vitest";

import type { PaletteColor } from "../types/image";
import {
  canDeleteColorInSelection,
  colorsEqual,
  findPaletteColor,
} from "./colorSelection";

const palette: PaletteColor[] = [
  { r: 150, g: 150, b: 150, a: 255, pixelCount: 12 },
  { r: 152, g: 152, b: 152, a: 255, pixelCount: 4 },
  { r: 150, g: 150, b: 150, a: 128, pixelCount: 2 },
];

describe("identidad de color para eliminación selectiva", () => {
  it("compara colores por RGBA exacto sin aceptar tonos parecidos", () => {
    expect(colorsEqual({ r: 150, g: 150, b: 150, a: 255 }, palette[0])).toBe(true);
    expect(colorsEqual({ r: 152, g: 152, b: 152, a: 255 }, palette[0])).toBe(false);
    expect(colorsEqual({ r: 150, g: 150, b: 150, a: 128 }, palette[0])).toBe(false);
  });

  it("encuentra la entrada vigente de la paleta con su recuento actualizado", () => {
    const selected = { r: 150, g: 150, b: 150, a: 255 };
    expect(findPaletteColor(palette, selected)?.pixelCount).toBe(12);

    const updated: PaletteColor[] = [
      { r: 150, g: 150, b: 150, a: 255, pixelCount: 7 },
      { r: 152, g: 152, b: 152, a: 255, pixelCount: 4 },
    ];
    expect(findPaletteColor(updated, selected)?.pixelCount).toBe(7);

    expect(findPaletteColor(updated, { r: 151, g: 151, b: 151, a: 255 })).toBeNull();
    expect(findPaletteColor(updated, null)).toBeNull();
  });

  it("habilita la acción solo con cuantización, paleta, lazo, color y sin procesar", () => {
    const base = {
      colorReductionEnabled: true,
      hasPalette: true,
      hasLassoSelection: true,
      hasSelectedColor: true,
      isProcessing: false,
    };
    expect(canDeleteColorInSelection(base)).toBe(true);
    expect(canDeleteColorInSelection({ ...base, colorReductionEnabled: false })).toBe(false);
    expect(canDeleteColorInSelection({ ...base, hasPalette: false })).toBe(false);
    expect(canDeleteColorInSelection({ ...base, hasLassoSelection: false })).toBe(false);
    expect(canDeleteColorInSelection({ ...base, hasSelectedColor: false })).toBe(false);
    expect(canDeleteColorInSelection({ ...base, isProcessing: true })).toBe(false);
  });
});
