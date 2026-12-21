import type { PaletteColor, RgbaColor } from "../types/image";

export interface ColorDeletionAvailability {
  colorReductionEnabled: boolean;
  hasPalette: boolean;
  hasLassoSelection: boolean;
  hasSelectedColor: boolean;
  isProcessing: boolean;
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

/** Determina si la acción explícita de eliminar color puede ejecutarse. */
export function canDeleteColorInSelection(
  availability: ColorDeletionAvailability,
): boolean {
  return (
    availability.colorReductionEnabled &&
    availability.hasPalette &&
    availability.hasLassoSelection &&
    availability.hasSelectedColor &&
    !availability.isProcessing
  );
}
