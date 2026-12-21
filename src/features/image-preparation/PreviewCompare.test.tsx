import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import PreviewCompare from "./PreviewCompare";

const originalUrl = "stitch://localhost/preview/img-1/original?v=0";
const resultUrl = "stitch://localhost/preview/img-1/result?v=3";

function renderCompare(
  viewMode: "compare" | "result" | "original",
  comparePercent = 40,
) {
  return renderToStaticMarkup(
    <PreviewCompare
      originalUrl={originalUrl}
      resultUrl={resultUrl}
      imageAspectRatio={4 / 3}
      viewMode={viewMode}
      comparePercent={comparePercent}
      onComparePercentChange={() => undefined}
    />,
  );
}

describe("comparador original/resultado", () => {
  it("apila original y resultado en el mismo contenedor con etiquetas y recorte", () => {
    const html = renderCompare("compare", 40);
    expect(html).toContain('alt="Resultado procesado"');
    expect(html).toContain('alt="Imagen original"');
    expect(html).toContain(">Original<");
    expect(html).toContain(">Resultado<");
    expect(html).toContain("clip-path:inset(0 60% 0 0)");
    expect(html).toContain('id="compare-range"');
    expect(html).toContain("40% de la vista muestra la imagen original");
    expect(html.match(/class="preview-compare__image/g)?.length).toBe(2);
  });

  it("permite alternar rápidamente entre resultado y original", () => {
    const resultHtml = renderCompare("result");
    expect(resultHtml).toContain('alt="Resultado procesado"');
    expect(resultHtml).not.toContain('alt="Imagen original"');
    expect(resultHtml).toContain(">Resultado<");

    const originalHtml = renderCompare("original");
    expect(originalHtml).toContain('alt="Resultado procesado"');
    expect(originalHtml).toContain(">Original<");
    expect(originalHtml).toContain("preview-compare__label--left");
  });
});
