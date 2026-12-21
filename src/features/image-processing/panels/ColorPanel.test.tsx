import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import type {
  ColorReductionSettings,
  PaletteColor,
} from "../../../types/image";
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

interface PanelOverrides {
  colorReduction?: ColorReductionSettings;
  palette?: PaletteColor[];
  colorCount?: number;
  isProcessing?: boolean;
  mode?: "delete" | "merge";
  selectedColors?: PaletteColor[];
  hasLassoSelection?: boolean;
  canDeleteInSelection?: boolean;
  canMergeInSelection?: boolean;
}

function renderPanel(overrides: PanelOverrides = {}) {
  return renderToStaticMarkup(
    <ColorPanel
      colorReduction={overrides.colorReduction ?? colorReduction}
      palette={overrides.palette ?? palette}
      colorCount={overrides.colorCount ?? palette.length}
      isProcessing={overrides.isProcessing ?? false}
      mode={overrides.mode ?? "delete"}
      selectedColors={overrides.selectedColors ?? []}
      hasLassoSelection={overrides.hasLassoSelection ?? false}
      canDeleteInSelection={overrides.canDeleteInSelection ?? false}
      canMergeInSelection={overrides.canMergeInSelection ?? false}
      onPatch={() => undefined}
      onModeChange={() => undefined}
      onSelectColor={() => undefined}
      onClearSelection={() => undefined}
      onSwapMergeColors={() => undefined}
      onDeleteColorsInSelection={() => undefined}
      onMergeColorsInSelection={() => undefined}
      onReset={() => undefined}
    />,
  );
}

describe("panel Color: selección múltiple y unión", () => {
  it("muestra la paleta, varias muestras seleccionadas, el recuento y la acción de eliminar", () => {
    const html = renderPanel({
      selectedColors: [palette[0], palette[1]],
      hasLassoSelection: true,
      canDeleteInSelection: true,
    });
    expect(html).toContain('aria-label="Color #141414, 30 píxeles"');
    expect(html).toContain('aria-label="Color #969696, 12 píxeles"');
    expect(html).toContain('aria-label="Color #c82828, 5 píxeles"');
    expect(html.match(/aria-pressed="true"/g)?.length).toBe(3);
    expect(html.match(/palette-swatch is-selected/g)?.length).toBe(2);
    expect(html).toContain("2 colores seleccionados");
    expect(html).toContain("Limpiar selección");
    expect(html).toContain("Eliminar colores en selección");
    expect(html).not.toContain("Unir colores en selección");
    expect(html).not.toContain('disabled="">Eliminar colores en selección');
  });

  it("mantiene la acción de eliminar deshabilitada cuando faltan requisitos", () => {
    const withoutLasso = renderPanel({
      selectedColors: [palette[1]],
      hasLassoSelection: false,
      canDeleteInSelection: false,
    });
    expect(withoutLasso).toContain("Dibuja un lazo con la herramienta Lazo");
    expect(withoutLasso).toContain(
      'disabled="">Eliminar colores en selección</button>',
    );

    const withoutColors = renderPanel({
      selectedColors: [],
      hasLassoSelection: true,
      canDeleteInSelection: false,
    });
    expect(withoutColors).toContain("Ningún color seleccionado.");
    expect(withoutColors).toContain(
      "Selecciona uno o varios colores de la paleta.",
    );
    expect(withoutColors).toContain(
      'disabled="">Eliminar colores en selección</button>',
    );

    const disabledReduction = renderPanel({
      colorReduction: { ...colorReduction, enabled: false },
      palette: [],
      colorCount: 0,
      hasLassoSelection: true,
      canDeleteInSelection: false,
    });
    expect(disabledReduction).toContain(
      "Activa la reducción de colores para obtener una paleta.",
    );
    expect(disabledReduction).toContain(
      'disabled="">Eliminar colores en selección</button>',
    );
  });

  it("muestra origen y destino con roles claros y la acción de unir", () => {
    const html = renderPanel({
      mode: "merge",
      selectedColors: [palette[0], palette[1]],
      hasLassoSelection: true,
      canMergeInSelection: true,
    });
    expect(html).toContain("Unir colores en selección");
    expect(html).not.toContain("Eliminar colores en selección");
    expect(html).toContain(">Origen<");
    expect(html).toContain(">Destino<");
    expect(html).toContain("#141414 · 30 píxeles");
    expect(html).toContain("#969696 · 12 píxeles");
    expect(html).toContain('aria-label="Color #141414, 30 píxeles, origen"');
    expect(html).toContain('aria-label="Color #969696, 12 píxeles, destino"');
    expect(html).toContain("palette-item__role");
    expect(html).toContain("Intercambiar");
    expect(html).toContain('title="Intercambiar origen y destino"');
    expect(html).not.toContain('disabled="">Unir colores en selección');
  });

  it("guía la selección de origen y destino y deshabilita unir hasta tener dos colores", () => {
    const noColors = renderPanel({
      mode: "merge",
      selectedColors: [],
      hasLassoSelection: true,
      canMergeInSelection: false,
    });
    expect(noColors).toContain("Elige el primer color de la paleta.");
    expect(noColors).toContain("Elige el segundo color de la paleta.");
    expect(noColors).toContain(
      "Elige el color de origen (primer clic) y el de destino (segundo clic).",
    );
    expect(noColors).toContain('disabled="">Unir colores en selección</button>');

    const onlyOrigin = renderPanel({
      mode: "merge",
      selectedColors: [palette[0]],
      hasLassoSelection: true,
      canMergeInSelection: false,
    });
    expect(onlyOrigin).toContain("#141414 · 30 píxeles");
    expect(onlyOrigin).toContain("Elige el segundo color de la paleta.");
    expect(onlyOrigin).toContain("Elige el color de destino (segundo clic).");
    expect(onlyOrigin).toContain(
      'disabled="">Unir colores en selección</button>',
    );
    expect(onlyOrigin).toContain(
      'aria-label="Color #141414, 30 píxeles, origen"',
    );
  });

  it("actualiza recuentos de la selección cuando cambia la paleta", () => {
    const updatedPalette: PaletteColor[] = [
      { ...palette[1], pixelCount: 7 },
      palette[2],
    ];
    const html = renderPanel({
      palette: updatedPalette,
      selectedColors: [updatedPalette[0]],
      hasLassoSelection: true,
      canDeleteInSelection: true,
    });
    expect(html).toContain('aria-label="Color #969696, 7 píxeles"');
    expect(html).toContain("1 color seleccionado");
    expect(html).not.toContain("#141414");
  });
});
