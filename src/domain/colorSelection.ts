import type { PaletteColor, RgbaColor } from "../types/image";
import type { NormalizedPoint } from "../utils/geometry";

/** Operación disponible en la pestaña Color del procesamiento. */
export type ColorOperationMode = "delete" | "merge";

export interface ColorDeletionAvailability {
  colorReductionEnabled: boolean;
  hasPalette: boolean;
  hasLassoSelection: boolean;
  selectedColorCount: number;
  isProcessing: boolean;
}

export interface ColorMergeAvailability {
  colorReductionEnabled: boolean;
  hasPalette: boolean;
  hasLassoSelection: boolean;
  hasSourceColor: boolean;
  hasTargetColor: boolean;
  isProcessing: boolean;
}

/** Estado temporal del panel Color: modo, selección y lazo activo. */
export interface ColorWorkspaceState {
  mode: ColorOperationMode;
  selectedColors: RgbaColor[];
  lassoSelection: NormalizedPoint[] | null;
}

/** Compara dos colores por identidad RGBA exacta, sin aproximación. */
export function colorsEqual(left: RgbaColor, right: RgbaColor): boolean {
  return (
    left.r === right.r &&
    left.g === right.g &&
    left.b === right.b &&
    left.a === right.a
  );
}

function toRgba(color: RgbaColor): RgbaColor {
  return { r: color.r, g: color.g, b: color.b, a: color.a };
}

/**
 * Busca en la paleta actual el color seleccionado por identidad exacta.
 * Devuelve la entrada actualizada (con su recuento de píxeles vigente) o null
 * si ese color ya no está presente en el resultado.
 */
export function findPaletteColor(
  palette: PaletteColor[],
  selected: RgbaColor | null,
): PaletteColor | null {
  if (!selected) return null;
  return palette.find((entry) => colorsEqual(entry, selected)) ?? null;
}

/** Indica si un color concreto está dentro de la selección activa. */
export function isColorSelected(
  selected: RgbaColor[],
  color: RgbaColor,
): boolean {
  return selected.some((entry) => colorsEqual(entry, color));
}

/**
 * Alterna un color en la selección múltiple de eliminación. No requiere
 * teclas modificadoras: un clic añade y otro clic del mismo color lo quita.
 */
export function toggleColorSelection(
  selected: RgbaColor[],
  color: RgbaColor,
): RgbaColor[] {
  if (isColorSelected(selected, color)) {
    return selected.filter((entry) => !colorsEqual(entry, color));
  }
  return [...selected, toRgba(color)];
}

/**
 * Gestiona la selección ordenada de la unión: el primer color es el origen y
 * el segundo el destino. Volver a pulsar un color seleccionado lo quita; si ya
 * hay dos colores, un tercer color inicia una selección nueva como origen.
 */
export function selectMergeColor(
  selected: RgbaColor[],
  color: RgbaColor,
): RgbaColor[] {
  const index = selected.findIndex((entry) => colorsEqual(entry, color));
  if (index >= 0) {
    return selected.filter((_, position) => position !== index);
  }
  if (selected.length >= 2) {
    return [toRgba(color)];
  }
  return [...selected, toRgba(color)];
}

/** Intercambia origen y destino cuando ambos están seleccionados. */
export function swapMergeColors(selected: RgbaColor[]): RgbaColor[] {
  if (selected.length !== 2) return selected;
  return [selected[1], selected[0]];
}

/**
 * Depura la selección tras actualizar la paleta: conserva solo colores que
 * siguen existiendo por identidad exacta y mantiene la misma referencia si no
 * cambia nada.
 */
export function pruneSelectedColors(
  selected: RgbaColor[],
  palette: PaletteColor[],
): RgbaColor[] {
  const next = selected.filter(
    (color) => findPaletteColor(palette, color) !== null,
  );
  return next.length === selected.length ? selected : next;
}

/** Resuelve la selección contra la paleta vigente con sus recuentos actuales. */
export function resolveSelectedPaletteColors(
  selected: RgbaColor[],
  palette: PaletteColor[],
): PaletteColor[] {
  return selected
    .map((color) => findPaletteColor(palette, color))
    .filter((entry): entry is PaletteColor => entry !== null);
}

/** Estado inicial del panel Color. */
export function createColorWorkspaceState(): ColorWorkspaceState {
  return { mode: "delete", selectedColors: [], lassoSelection: null };
}

/** Cambia el modo de operación y limpia la selección de colores. */
export function setColorWorkspaceMode(
  state: ColorWorkspaceState,
  mode: ColorOperationMode,
): ColorWorkspaceState {
  if (state.mode === mode) return state;
  return { ...state, mode, selectedColors: [] };
}

/** Aplica la selección de un color según el modo activo. */
export function selectColorInWorkspace(
  state: ColorWorkspaceState,
  color: RgbaColor,
): ColorWorkspaceState {
  const selectedColors =
    state.mode === "delete"
      ? toggleColorSelection(state.selectedColors, color)
      : selectMergeColor(state.selectedColors, color);
  return { ...state, selectedColors };
}

/** Limpia la selección de colores sin tocar el lazo. */
export function clearColorWorkspaceSelection(
  state: ColorWorkspaceState,
): ColorWorkspaceState {
  if (state.selectedColors.length === 0) return state;
  return { ...state, selectedColors: [] };
}

/** Intercambia origen y destino en modo unión sin tocar el lazo. */
export function swapColorWorkspaceMerge(
  state: ColorWorkspaceState,
): ColorWorkspaceState {
  if (state.mode !== "merge") return state;
  const selectedColors = swapMergeColors(state.selectedColors);
  if (selectedColors === state.selectedColors) return state;
  return { ...state, selectedColors };
}

/** Guarda o limpia el lazo activo; las operaciones de color no lo borran. */
export function setColorWorkspaceLasso(
  state: ColorWorkspaceState,
  lassoSelection: NormalizedPoint[] | null,
): ColorWorkspaceState {
  return { ...state, lassoSelection };
}

/**
 * Depura la selección cuando cambia la paleta sin modificar el modo ni el lazo
 * activo, de modo que el usuario pueda seguir corrigiendo la misma zona.
 */
export function pruneColorWorkspaceForPalette(
  state: ColorWorkspaceState,
  palette: PaletteColor[],
): ColorWorkspaceState {
  const selectedColors = pruneSelectedColors(state.selectedColors, palette);
  if (selectedColors === state.selectedColors) return state;
  return { ...state, selectedColors };
}

/** Determina si la acción explícita de eliminar colores puede ejecutarse. */
export function canDeleteColorsInSelection(
  availability: ColorDeletionAvailability,
): boolean {
  return (
    availability.colorReductionEnabled &&
    availability.hasPalette &&
    availability.hasLassoSelection &&
    availability.selectedColorCount > 0 &&
    !availability.isProcessing
  );
}

/** Determina si la acción explícita de unir colores puede ejecutarse. */
export function canMergeColorsInSelection(
  availability: ColorMergeAvailability,
): boolean {
  return (
    availability.colorReductionEnabled &&
    availability.hasPalette &&
    availability.hasLassoSelection &&
    availability.hasSourceColor &&
    availability.hasTargetColor &&
    !availability.isProcessing
  );
}
