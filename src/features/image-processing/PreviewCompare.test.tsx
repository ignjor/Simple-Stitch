import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import PreviewCompare, {
  type CanvasTool,
  type PreviewViewMode,
} from "./PreviewCompare";

const originalUrl = "stitch://localhost/preview/img-1/original?v=0";
const resultUrl = "stitch://localhost/preview/img-1/result?v=3";

function renderCompare(
  viewMode: PreviewViewMode,
  comparePercent = 40,
  options: {
    activeTool?: CanvasTool;
    brushSize?: number;
    isSampling?: boolean;
    preservePaletteColors?: boolean;
  } = {},
) {
  return renderToStaticMarkup(
    <PreviewCompare
      originalUrl={originalUrl}
      resultUrl={resultUrl}
      imageAspectRatio={4 / 3}
      imageWidth={800}
      imageHeight={600}
      viewMode={viewMode}
      comparePercent={comparePercent}
      onComparePercentChange={() => undefined}
      activeTool={options.activeTool ?? "pan"}
      brushSize={options.brushSize ?? 24}
      isSampling={options.isSampling ?? false}
      preservePaletteColors={options.preservePaletteColors ?? false}
      resetSignal={0}
      onSample={() => undefined}
      onRegionSelect={() => undefined}
      onStrokeCommit={() => undefined}
    />,
  );
}

describe("comparador y visor de procesamiento", () => {
  it("superpone resultado y original en el mismo encuadre con etiquetas y recorte", () => {
    const html = renderCompare("compare", 40);
    expect(html).toContain('aria-label="Resultado procesado"');
    expect(html).toContain('alt="Imagen original"');
    expect(html).toContain(">Original<");
    expect(html).toContain(">Resultado<");
    expect(html).toContain("clip-path:inset(0 60% 0 0)");
    expect(html).toContain('id="compare-range"');
    expect(html).toContain("40% de la vista muestra la imagen original");
    expect(html).toContain("preview-compare__handle");
    expect(html).toContain("preview-compare__canvas");
  });

  it("alterna entre resultado y original sin duplicar capas", () => {
    const resultHtml = renderCompare("result");
    expect(resultHtml).toContain('aria-label="Resultado procesado"');
    expect(resultHtml).not.toContain('alt="Imagen original"');
    expect(resultHtml).toContain(">Resultado<");

    const originalHtml = renderCompare("original");
    expect(originalHtml).toContain('alt="Imagen original"');
    expect(originalHtml).toContain(">Original<");
    expect(originalHtml).toContain("preview-compare__label--left");
    expect(originalHtml).toContain('aria-label="Resultado procesado" hidden=""');
  });

  it("muestra controles visibles de zoom y porcentaje", () => {
    const html = renderCompare("compare");
    expect(html).toContain('aria-label="Zoom del visor"');
    expect(html).toContain('aria-label="Acercar"');
    expect(html).toContain('aria-label="Alejar"');
    expect(html).toContain("100%");
    expect(html).toContain("Ajustar");
    // En el encuadre ajustado (100 %) no se puede alejar más ni reajustar.
    expect(html).toContain('aria-label="Alejar" title="Alejar" disabled=""');
  });

  it("indica la herramienta activa y muestra el pincel en herramientas de pintura", () => {
    const eraseHtml = renderCompare("result", 40, {
      activeTool: "erase",
      brushSize: 32,
    });
    expect(eraseHtml).toContain("Pinta sobre la imagen para borrar");
    expect(eraseHtml).toContain("preview-brush-cursor");

    const restoreHtml = renderCompare("result", 40, { activeTool: "restore" });
    expect(restoreHtml).toContain("recuperar los píxeles originales");
    expect(restoreHtml).toContain("preview-brush-cursor is-restore");

    const regionHtml = renderCompare("result", 40, { activeTool: "region" });
    expect(regionHtml).toContain("Haz clic sobre una zona cerrada");
  });

  it("muestra el resultado sin interpolación visual cuando se conserva la paleta", () => {
    const html = renderCompare("result", 40, { preservePaletteColors: true });
    expect(html).toContain("image-rendering:pixelated");
  });
});
