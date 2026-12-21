import { describe, expect, it } from "vitest";

import type { PaletteColor, RgbaColor } from "../types/image";
import {
  canDeleteColorsInSelection,
  canMergeColorsInSelection,
  clearColorWorkspaceSelection,
  colorsEqual,
  createColorWorkspaceState,
  findPaletteColor,
  isColorSelected,
  pruneColorWorkspaceForPalette,
  pruneSelectedColors,
  resolveSelectedPaletteColors,
  selectColorInWorkspace,
  selectMergeColor,
  setColorWorkspaceLasso,
  setColorWorkspaceMode,
  swapColorWorkspaceMerge,
  swapMergeColors,
  toggleColorSelection,
} from "./colorSelection";

const palette: PaletteColor[] = [
  { r: 150, g: 150, b: 150, a: 255, pixelCount: 12 },
  { r: 152, g: 152, b: 152, a: 255, pixelCount: 4 },
  { r: 150, g: 150, b: 150, a: 128, pixelCount: 2 },
  { r: 200, g: 40, b: 40, a: 255, pixelCount: 6 },
];

const gray: RgbaColor = { r: 150, g: 150, b: 150, a: 255 };
const nearGray: RgbaColor = { r: 152, g: 152, b: 152, a: 255 };
const semiGray: RgbaColor = { r: 150, g: 150, b: 150, a: 128 };
const red: RgbaColor = { r: 200, g: 40, b: 40, a: 255 };
const lasso = [
  { x: 0.1, y: 0.1 },
  { x: 0.9, y: 0.1 },
  { x: 0.9, y: 0.9 },
];

describe("identidad de color para operaciones con lazo", () => {
  it("compara colores por RGBA exacto sin aceptar tonos parecidos", () => {
    expect(colorsEqual(gray, palette[0])).toBe(true);
    expect(colorsEqual(nearGray, palette[0])).toBe(false);
    expect(colorsEqual(semiGray, palette[0])).toBe(false);
  });

  it("encuentra la entrada vigente de la paleta con su recuento actualizado", () => {
    expect(findPaletteColor(palette, gray)?.pixelCount).toBe(12);

    const updated: PaletteColor[] = [
      { ...palette[0], pixelCount: 7 },
      palette[1],
    ];
    expect(findPaletteColor(updated, gray)?.pixelCount).toBe(7);
    expect(findPaletteColor(updated, { r: 151, g: 151, b: 151, a: 255 })).toBeNull();
    expect(findPaletteColor(updated, null)).toBeNull();
  });

  it("selecciona y deselecciona varios colores por clic sin teclas modificadoras", () => {
    let selected: RgbaColor[] = [];
    selected = toggleColorSelection(selected, gray);
    selected = toggleColorSelection(selected, red);
    expect(selected).toEqual([gray, red]);
    expect(isColorSelected(selected, gray)).toBe(true);
    expect(isColorSelected(selected, nearGray)).toBe(false);
    expect(isColorSelected(selected, semiGray)).toBe(false);

    selected = toggleColorSelection(selected, gray);
    expect(selected).toEqual([red]);
    selected = toggleColorSelection(selected, red);
    expect(selected).toEqual([]);
  });

  it("depura colores desaparecidos y resuelve recuentos vigentes", () => {
    const current: PaletteColor[] = [
      { ...palette[0], pixelCount: 5 },
      palette[3],
    ];
    const selected = [gray, nearGray, red];
    expect(pruneSelectedColors(selected, current)).toEqual([gray, red]);
    expect(resolveSelectedPaletteColors(selected, current)).toEqual([
      { ...palette[0], pixelCount: 5 },
      palette[3],
    ]);
    expect(pruneSelectedColors([gray], current)).toEqual([gray]);
    const same = pruneSelectedColors(selected, palette);
    expect(same).toBe(selected);
  });

  it("asigna origen y destino en el orden de clic, evita duplicados e intercambia", () => {
    let selected = selectMergeColor([], gray);
    expect(selected).toEqual([gray]);
    selected = selectMergeColor(selected, gray);
    expect(selected).toEqual([]);
    selected = selectMergeColor([], gray);
    selected = selectMergeColor(selected, red);
    expect(selected).toEqual([gray, red]);
    expect(swapMergeColors(selected)).toEqual([red, gray]);
    const single = [gray];
    expect(swapMergeColors(single)).toBe(single);
    selected = selectMergeColor(selected, nearGray);
    expect(selected).toEqual([nearGray]);
  });
});

describe("estado del panel Color y habilitación de acciones", () => {
  it("mantiene el lazo al seleccionar, limpiar, intercambiar y depurar la selección", () => {
    let workspace = setColorWorkspaceLasso(createColorWorkspaceState(), lasso);
    workspace = selectColorInWorkspace(workspace, gray);
    workspace = selectColorInWorkspace(workspace, red);
    expect(workspace.selectedColors).toEqual([gray, red]);
    expect(workspace.lassoSelection).toEqual(lasso);

    workspace = clearColorWorkspaceSelection(workspace);
    expect(workspace.selectedColors).toEqual([]);
    expect(workspace.lassoSelection).toEqual(lasso);

    workspace = setColorWorkspaceMode(workspace, "merge");
    expect(workspace.selectedColors).toEqual([]);
    workspace = selectColorInWorkspace(workspace, gray);
    workspace = selectColorInWorkspace(workspace, red);
    workspace = swapColorWorkspaceMerge(workspace);
    expect(workspace.selectedColors).toEqual([red, gray]);
    expect(workspace.lassoSelection).toEqual(lasso);

    workspace = pruneColorWorkspaceForPalette(workspace, [palette[0]]);
    expect(workspace.selectedColors).toEqual([gray]);
    expect(workspace.mode).toBe("merge");
    expect(workspace.lassoSelection).toEqual(lasso);
  });

  it("al cambiar de modo limpia la selección pero conserva el lazo", () => {
    let workspace = setColorWorkspaceLasso(createColorWorkspaceState(), lasso);
    workspace = selectColorInWorkspace(workspace, gray);
    workspace = setColorWorkspaceMode(workspace, "merge");
    expect(workspace.mode).toBe("merge");
    expect(workspace.selectedColors).toEqual([]);
    expect(workspace.lassoSelection).toEqual(lasso);
  });

  it("habilita eliminar solo con cuantización, paleta, lazo, colores y sin procesar", () => {
    const base = {
      colorReductionEnabled: true,
      hasPalette: true,
      hasLassoSelection: true,
      selectedColorCount: 2,
      isProcessing: false,
    };
    expect(canDeleteColorsInSelection(base)).toBe(true);
    expect(
      canDeleteColorsInSelection({ ...base, colorReductionEnabled: false }),
    ).toBe(false);
    expect(canDeleteColorsInSelection({ ...base, hasPalette: false })).toBe(false);
    expect(canDeleteColorsInSelection({ ...base, hasLassoSelection: false })).toBe(false);
    expect(canDeleteColorsInSelection({ ...base, selectedColorCount: 0 })).toBe(false);
    expect(canDeleteColorsInSelection({ ...base, isProcessing: true })).toBe(false);
  });

  it("habilita unir solo con lazo, dos colores distintos y sin procesar", () => {
    const base = {
      colorReductionEnabled: true,
      hasPalette: true,
      hasLassoSelection: true,
      hasSourceColor: true,
      hasTargetColor: true,
      isProcessing: false,
    };
    expect(canMergeColorsInSelection(base)).toBe(true);
    expect(
      canMergeColorsInSelection({ ...base, colorReductionEnabled: false }),
    ).toBe(false);
    expect(canMergeColorsInSelection({ ...base, hasPalette: false })).toBe(false);
    expect(canMergeColorsInSelection({ ...base, hasLassoSelection: false })).toBe(false);
    expect(canMergeColorsInSelection({ ...base, hasSourceColor: false })).toBe(false);
    expect(canMergeColorsInSelection({ ...base, hasTargetColor: false })).toBe(false);
    expect(canMergeColorsInSelection({ ...base, isProcessing: true })).toBe(false);
  });
});
