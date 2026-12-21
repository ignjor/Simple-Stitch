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
    lassoSelection?: { x: number; y: number }[] | null;
    isProcessing?: boolean;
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
      isProcessing={options.isProcessing ?? false}
      lassoSelection={options.lassoSelection ?? null}
      onLassoComplete={() => undefined}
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

  it("indica la herramienta Lazo y dibuja el contorno de la selección activa", () => {
    const lassoSelection = [
      { x: 0.1, y: 0.1 },
      { x: 0.9, y: 0.1 },
      { x: 0.5, y: 0.8 },
    ];
    const html = renderCompare("result", 40, {
      activeTool: "lasso",
      lassoSelection,
    });
    expect(html).toContain("is-lasso-tool");
    expect(html).toContain("Dibuja un lazo alrededor de la zona");
    expect(html).toContain("preview-lasso");
    expect(html).toContain('class="preview-lasso__shape"');
    expect(html).toContain("<polygon");
  });

  it("conserva la selección del lazo en modo comparación sin interferir con el visor", () => {
    const html = renderCompare("compare", 40, {
      activeTool: "lasso",
      lassoSelection: [
        { x: 0.2, y: 0.2 },
        { x: 0.8, y: 0.2 },
        { x: 0.8, y: 0.8 },
      ],
    });
    expect(html).toContain("preview-compare__handle");
    expect(html).toContain('aria-label="Zoom del visor"');
    expect(html).toContain("preview-lasso__shape");
  });

  it("muestra el indicador de procesamiento debajo del canvas solo mientras procesa", () => {
    const idle = renderCompare("result", 40, { isProcessing: false });
    expect(idle).toContain('class="preview-processing"');
    expect(idle).not.toContain("Procesando imagen…");
    expect(idle).not.toContain("preview-processing__icon");

    const busy = renderCompare("compare", 40, { isProcessing: true });
    expect(busy).toContain('class="preview-processing"');
    expect(busy).toContain("Procesando imagen…");
    expect(busy).toContain("preview-processing__icon");
    expect(busy).toContain("lucide-loader-circle");
    // El indicador queda entre el canvas y el control del comparador.
    const stageIndex = busy.indexOf("preview-compare-wrap");
    const indicatorIndex = busy.indexOf("preview-processing");
    const controlIndex = busy.indexOf("compare-range");
    expect(stageIndex).toBeGreaterThan(-1);
    expect(indicatorIndex).toBeGreaterThan(stageIndex);
    expect(controlIndex).toBeGreaterThan(indicatorIndex);
  });
});
