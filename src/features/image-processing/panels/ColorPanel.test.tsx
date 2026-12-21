import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import type { ColorReductionSettings, PaletteColor } from "../../../types/image";
import ColorPanel from "./ColorPanel";

const colorReduction: ColorReductionSettings = {
  enabled: true,
  maxColors: 16,
  dithering: false,
};

const palette: PaletteColor[] = [
  { r: 20, g: 20, b: 20, a: 255, pixelCount: 30 },
  { r: 150, g: 150, b: 150, a: 255, pixelCount: 12 },
  { r: 200, g: 40, b: 40, a: 255, pixelCount: 5 },
];

function renderPanel(
  overrides: Partial<{
    colorReduction: ColorReductionSettings;
    palette: PaletteColor[];
    colorCount: number;
    isProcessing: boolean;
    selectedColor: PaletteColor | null;
    hasLassoSelection: boolean;
    canDeleteInSelection: boolean;
  }> = {},
) {
  return renderToStaticMarkup(
    <ColorPanel
      colorReduction={overrides.colorReduction ?? colorReduction}
      palette={overrides.palette ?? palette}
      colorCount={overrides.colorCount ?? palette.length}
      isProcessing={overrides.isProcessing ?? false}
      selectedColor={overrides.selectedColor ?? null}
      hasLassoSelection={overrides.hasLassoSelection ?? false}
      canDeleteInSelection={overrides.canDeleteInSelection ?? false}
      onPatch={() => undefined}
      onSelectColor={() => undefined}
      onDeleteColorInSelection={() => undefined}
      onReset={() => undefined}
    />,
  );
}

describe("panel de color y eliminación selectiva", () => {
  it("muestra la paleta con recuentos, muestras seleccionables y acción explícita", () => {
    const html = renderPanel({
      selectedColor: palette[1],
      hasLassoSelection: true,
      canDeleteInSelection: true,
    });
    expect(html).toContain('aria-label="Color #141414, 30 píxeles"');
    expect(html).toContain('aria-label="Color #969696, 12 píxeles"');
    expect(html).toContain('aria-label="Color #c82828, 5 píxeles"');
    expect(html.match(/aria-pressed="true"/g)?.length).toBe(1);
    expect(html).toContain("palette-swatch is-selected");
    expect(html).toContain("#969696 · 12 píxeles");
    expect(html).toContain("Eliminar color en selección");
    expect(html).not.toContain('disabled=""');
  });

  it("mantiene la acción deshabilitada cuando faltan requisitos", () => {
    const withoutLasso = renderPanel({
      selectedColor: palette[1],
      hasLassoSelection: false,
      canDeleteInSelection: false,
    });
    expect(withoutLasso).toContain("Dibuja un lazo con la herramienta Lazo");
    expect(withoutLasso).toContain(
      'disabled="">Eliminar color en selección</button>',
    );

    const withoutColor = renderPanel({
      selectedColor: null,
      hasLassoSelection: true,
      canDeleteInSelection: false,
    });
    expect(withoutColor).toContain("Ningún color seleccionado.");
    expect(withoutColor).toContain("Selecciona un color de la paleta.");
    expect(withoutColor).toContain(
      'disabled="">Eliminar color en selección</button>',
    );

    const disabledReduction = renderPanel({
      colorReduction: { ...colorReduction, enabled: false },
      palette: [],
      colorCount: 0,
      selectedColor: null,
      hasLassoSelection: true,
      canDeleteInSelection: false,
    });
    expect(disabledReduction).toContain(
      "Activa la reducción de colores para obtener una paleta.",
    );
    expect(disabledReduction).toContain(
      'disabled="">Eliminar color en selección</button>',
    );
  });

  it("actualiza la referencia seleccionada y el recuento cuando cambia la paleta", () => {
    const updatedPalette: PaletteColor[] = [
      { ...palette[1], pixelCount: 7 },
      palette[2],
    ];
    const html = renderPanel({
      palette: updatedPalette,
      selectedColor: updatedPalette[0],
      hasLassoSelection: true,
      canDeleteInSelection: true,
    });
    expect(html).toContain('aria-label="Color #969696, 7 píxeles"');
    expect(html).toContain("#969696 · 7 píxeles");
    expect(html).not.toContain("#141414");
  });
});
