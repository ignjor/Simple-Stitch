import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { VectorInputInfo } from "../../types/vector";

vi.mock("react-router", () => ({
  Link: ({
    to,
    children,
    ...rest
  }: {
    to: string;
    children?: React.ReactNode;
  }) => (
    <a href={to} {...rest}>
      {children}
    </a>
  ),
}));

import VectorizationView, {
  type VectorizationViewProps,
} from "./VectorizationView";
import { buildVectorFixtureDocument } from "./vectorFixture";

const noop = () => undefined;

function readyInput(overrides: Partial<VectorInputInfo> = {}): VectorInputInfo {
  return {
    ready: true,
    blockers: [],
    rasterRevision: 4,
    rasterWidth: 200,
    rasterHeight: 100,
    paletteColorCount: 2,
    hasTransparency: true,
    partialAlphaPixels: 0,
    fullyTransparentPixels: 4000,
    ...overrides,
  };
}

function baseProps(
  overrides: Partial<VectorizationViewProps> = {},
): VectorizationViewProps {
  return {
    hoopName: "Bastidor 100 × 100",
    designSize: { widthMm: 100, heightMm: 50 },
    document: null,
    rasterUrl: null,
    outdated: false,
    stale: false,
    designChanged: false,
    canUndo: false,
    canRedo: false,
    inputInfo: readyInput(),
    isLoadingInput: false,
    isVectorizing: false,
    error: null,
    selectedComponentId: null,
    selectedNodeId: null,
    editMode: false,
    alphaThreshold: 128,
    onAlphaThresholdChange: noop,
    onVectorize: noop,
    onClearError: noop,
    onUndo: noop,
    onRedo: noop,
    onSelectComponent: noop,
    onSelectNode: noop,
    onToggleEditMode: noop,
    onCommitNodeMove: () => Promise.resolve(true),
    onCommitControlMove: () => Promise.resolve(true),
    onSelectColorForComponent: noop,
    onDeleteComponent: noop,
    onSetNodeType: noop,
    ...overrides,
  };
}

function renderView(overrides: Partial<VectorizationViewProps> = {}) {
  return renderToStaticMarkup(<VectorizationView {...baseProps(overrides)} />);
}

const RASTER_URL = "stitch://localhost/preview/img-1/result?v=4";

describe("vista de vectorización", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("muestra el estado inicial sin documento y los bloqueos de entrada", () => {
    const html = renderView({
      inputInfo: readyInput({
        ready: false,
        blockers: ["La reducción de colores está desactivada."],
      }),
    });
    expect(html).toContain("Vectorizar resultado");
    expect(html).toContain("Sin documento vectorial");
    expect(html).toContain("La reducción de colores está desactivada.");
    expect(html).toContain("Volver a Procesamiento");
    expect(html).toContain("Entrada de vectorización");
    expect(html).toContain("Umbral de alfa (1–255)");
    expect(html).toContain("Bastidor 100 × 100");
    expect(html).toMatch(/class="btn btn--primary" disabled=""/);
  });

  it("muestra el documento vectorial con visor, paleta y calidad del resultado", () => {
    const html = renderView({
      document: buildVectorFixtureDocument(),
      rasterUrl: RASTER_URL,
    });
    expect(html).toContain('viewBox="0 0 100 50"');
    expect(html).toContain("Propiedades del vector");
    expect(html).toContain("Calidad del resultado");
    expect(html).toContain("#dc1e1e");
    expect(html).toContain("#1e3cdc");
    expect(html).toContain("4304,00 mm²");
    expect(html).toContain("Coincidencia raster");
    expect(html).toContain("Volver a vectorizar");
    expect(html).toContain("documento v0");
    expect(html).toContain("Colores vectorizados");
  });

  it("muestra el indicador de vectorización mientras trabaja", () => {
    const html = renderView({
      document: buildVectorFixtureDocument(),
      isVectorizing: true,
    });
    expect(html).toContain("Vectorizando imagen…");
    expect(html).toContain("Vectorizando…");
    expect(html).toContain("vector-processing__icon");
  });

  it("advierte y bloquea comparación y edición cuando el raster cambió", () => {
    const html = renderView({
      document: buildVectorFixtureDocument(),
      stale: true,
      outdated: true,
      canUndo: true,
    });
    expect(html).toContain(
      "El resultado raster cambió desde la última vectorización",
    );
    expect(html).toContain("Volver a vectorizar");
    expect(html).toMatch(
      /aria-label="Deshacer cambio vectorial"[^>]*disabled=""/,
    );
    expect(html).toMatch(/disabled=""[^>]*>Raster</);
    expect(html).toMatch(/disabled=""[^>]*>Superponer</);
  });

  it("advierte cuando cambiaron el bastidor o el tamaño del diseño", () => {
    const html = renderView({
      document: buildVectorFixtureDocument(),
      designChanged: true,
      outdated: true,
    });
    expect(html).toContain(
      "El bastidor o el tamaño del diseño cambiaron desde la última vectorización",
    );
  });

  it("muestra la selección, la edición de nodos y la reasignación de color", () => {
    const html = renderView({
      document: buildVectorFixtureDocument(),
      selectedComponentId: "comp-0-0",
      selectedNodeId: "n1",
      editMode: true,
      canUndo: true,
      canRedo: true,
    });
    expect(html).toContain("Región seleccionada");
    expect(html).toContain("comp-0-0");
    expect(html).toContain("2000,00 mm²");
    expect(html).toContain("Límites compartidos");
    expect(html).toContain("Nodo n1:");
    expect(html).toContain("esquina");
    expect(html).toContain("Convertir en curva suave");
    expect(html).toContain("Eliminar componente");
    expect(html).toContain("Salir de edición de nodos");
    expect(html).toContain('data-node-id="n1"');
    expect(html).toContain("Asignar #1e3cdc al componente seleccionado");
    expect(html).not.toMatch(
      /aria-label="Deshacer cambio vectorial"[^>]*disabled=""/,
    );
  });

  it("muestra el error de la última operación y permite descartarlo", () => {
    const html = renderView({
      error: {
        code: "vectorization_failed",
        message: "No se pudo vectorizar la imagen: error de prueba.",
      },
    });
    expect(html).toContain("No se pudo vectorizar la imagen: error de prueba.");
    expect(html).toContain("Descartar aviso");
  });

  it("muestra la advertencia de píxeles semitransparentes antes de vectorizar", () => {
    const html = renderView({
      inputInfo: readyInput({ partialAlphaPixels: 42 }),
    });
    expect(html).toContain("Se detectaron 42 píxeles");
    expect(html).toContain("semitransparentes");
  });
});
