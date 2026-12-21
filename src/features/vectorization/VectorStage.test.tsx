import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import VectorStage, { type VectorViewMode } from "./VectorStage";
import { buildVectorFixtureDocument } from "./vectorFixture";

interface StageOptions {
  viewMode?: VectorViewMode;
  rasterUrl?: string | null;
  overlayOpacity?: number;
  selectedComponentId?: string | null;
  selectedNodeId?: string | null;
  editMode?: boolean;
  editable?: boolean;
  withCubic?: boolean;
}

function renderStage(options: StageOptions = {}) {
  const document = buildVectorFixtureDocument();
  if (options.withCubic) {
    const shared = document.boundaries.find(
      (boundary) => boundary.id === "boundary-1",
    );
    if (shared) {
      shared.geometry = {
        type: "cubic",
        c1: { x: 44, y: 10 },
        c2: { x: 44, y: 40 },
      };
    }
  }
  return renderToStaticMarkup(
    <VectorStage
      document={document}
      rasterUrl={options.rasterUrl ?? null}
      viewMode={options.viewMode ?? "vector"}
      overlayOpacity={options.overlayOpacity ?? 0.45}
      selectedComponentId={options.selectedComponentId ?? null}
      selectedNodeId={options.selectedNodeId ?? null}
      editMode={options.editMode ?? false}
      editable={options.editable ?? true}
      onSelectComponent={() => undefined}
      onSelectNode={() => undefined}
      onCommitNodeMove={() => true}
      onCommitControlMove={() => true}
    />,
  );
}

describe("visor vectorial SVG", () => {
  it("dibuja los componentes a partir de los límites tipados en milímetros", () => {
    const html = renderStage();
    expect(html).toContain('viewBox="0 0 100 50"');
    expect(html).toContain(
      'aria-label="Documento vectorial con 3 componentes en 2 colores"',
    );
    expect(html).toContain('data-component-id="comp-0-0"');
    expect(html).toContain('d="M0 0 L40 0 L40 50 L0 50 Z"');
    expect(html).toContain('data-component-id="comp-1-0"');
    expect(html).toContain('d="M40 50 L40 0 L80 0 L80 50 Z"');
    expect(html).toContain('fill="#dc1e1e"');
    expect(html).toContain('fill="#1e3cdc"');
    expect(html).toContain('fill-rule="nonzero"');
    expect(html).not.toContain("<img");
  });

  it("muestra solo el raster cuando se compara con la revisión de origen", () => {
    const html = renderStage({
      viewMode: "raster",
      rasterUrl: "stitch://localhost/preview/img-1/result?v=4",
    });
    expect(html).toContain('src="stitch://localhost/preview/img-1/result?v=4"');
    expect(html).toContain("Resultado raster procesado de la misma revisión");
    expect(html).not.toContain("vector-stage__svg");
    expect(html).not.toContain("data-component-id");
  });

  it("superpone raster y vector con la opacidad indicada", () => {
    const html = renderStage({
      viewMode: "overlay",
      rasterUrl: "stitch://localhost/preview/img-1/result?v=4",
      overlayOpacity: 0.35,
    });
    expect(html).toContain("<img");
    expect(html).toContain("<svg");
    expect(html).toContain("opacity:0.35");
    expect(html).toContain('data-component-id="comp-0-0"');
  });

  it("muestra nodos y manijas solo del componente seleccionado en modo edición", () => {
    const html = renderStage({
      editMode: true,
      withCubic: true,
      selectedComponentId: "comp-0-0",
      selectedNodeId: "n1",
    });
    expect(html).toContain('data-node-id="n0"');
    expect(html).toContain('data-node-id="n1"');
    expect(html).toContain('data-node-id="n3"');
    expect(html).not.toContain('data-node-id="n4"');
    expect(html).toContain('data-handle-id="boundary-1"');
    expect(html).toContain('data-handle-side="start"');
    expect(html).toContain('data-handle-side="end"');
    expect(html).toContain("Arrastra un nodo para moverlo");
  });

  it("no muestra nodos fuera del modo de edición o con el documento bloqueado", () => {
    const viewHtml = renderStage({ selectedComponentId: "comp-0-0" });
    expect(viewHtml).not.toContain("data-node-id");
    expect(viewHtml).toContain("Haz clic en una región para seleccionarla.");

    const blockedHtml = renderStage({
      editMode: true,
      editable: false,
      selectedComponentId: "comp-0-0",
    });
    expect(blockedHtml).not.toContain("data-node-id");
  });

  it("incluye zoom, ajuste a ventana, escala e indicador de porcentaje", () => {
    const html = renderStage();
    expect(html).toContain('aria-label="Zoom del visor vectorial"');
    expect(html).toContain('aria-label="Alejar"');
    expect(html).toContain('aria-label="Acercar"');
    expect(html).toContain("Ajustar");
    expect(html).toContain("100%");
    expect(html).toContain("Escala de referencia:");
    expect(html).toContain("mm");
  });
});
