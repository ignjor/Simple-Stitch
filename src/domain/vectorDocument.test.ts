import { describe, expect, it } from "vitest";

import { buildVectorFixtureDocument } from "../features/vectorization/vectorFixture";
import {
  applyProvisionalControlMove,
  applyProvisionalNodeMove,
  buildComponentPath,
  clampStagePointToDesignMm,
  componentCubicHandles,
  componentNodes,
  describeComponent,
  designMmToStagePoint,
  emptyProvisionalGeometry,
  formatMmNumber,
  indexVectorDocument,
  stagePointToDesignMm,
} from "./vectorDocument";

function documentWithCubicSharedBoundary() {
  const document = buildVectorFixtureDocument();
  const shared = document.boundaries.find(
    (boundary) => boundary.id === "boundary-1",
  );
  if (!shared) throw new Error("fixture sin límite compartido");
  shared.geometry = {
    type: "cubic",
    c1: { x: 44, y: 10 },
    c2: { x: 44, y: 40 },
  };
  return document;
}

describe("documento vectorial: rutas y límites compartidos", () => {
  it("construye el atributo d respetando la orientación de cada región", () => {
    const document = buildVectorFixtureDocument();
    const index = indexVectorDocument(document);
    const left = index.componentsById.get("comp-0-0");
    const right = index.componentsById.get("comp-1-0");
    if (!left || !right) throw new Error("componentes del fixture");

    expect(buildComponentPath(left, index)).toBe("M0 0 L40 0 L40 50 L0 50 Z");
    // La región derecha recorre el límite compartido en sentido inverso.
    expect(buildComponentPath(right, index)).toBe(
      "M40 50 L40 0 L80 0 L80 50 Z",
    );
    const shared = index.boundariesById.get("boundary-1");
    expect(shared?.shared).toBe(true);
    expect(shared?.uses.map((use) => [use.componentId, use.forward])).toEqual([
      ["comp-0-0", true],
      ["comp-1-0", false],
    ]);
  });

  it("incluye todos los contornos del componente y conserva los huecos", () => {
    const document = buildVectorFixtureDocument();
    const index = indexVectorDocument(document);
    const ring = index.componentsById.get("comp-0-1");
    if (!ring) throw new Error("componente con hueco");
    const path = buildComponentPath(ring, index);
    expect(path.match(/M/g)?.length).toBe(2);
    expect(path.match(/Z/g)?.length).toBe(2);
    expect(path).toContain("M84 10 L96 10 L96 40 L84 40 Z");
    expect(path).toContain("M88 18 L88 32 L92 32 L92 18 Z");
    expect(ring.holeCount).toBe(1);
    expect(componentNodes(ring, index)).toHaveLength(8);
  });

  it("invierte una curva Bézier compartida intercambiando sus controles", () => {
    const document = documentWithCubicSharedBoundary();
    const index = indexVectorDocument(document);
    const left = index.componentsById.get("comp-0-0");
    const right = index.componentsById.get("comp-1-0");
    if (!left || !right) throw new Error("componentes del fixture");
    expect(buildComponentPath(left, index)).toBe(
      "M0 0 L40 0 C44 10 44 40 40 50 L0 50 Z",
    );
    expect(buildComponentPath(right, index)).toBe(
      "M40 50 C44 40 44 10 40 0 L80 0 L80 50 Z",
    );
  });

  it("expone las manijas Bézier por límite y nodo", () => {
    const document = documentWithCubicSharedBoundary();
    const index = indexVectorDocument(document);
    const left = index.componentsById.get("comp-0-0");
    if (!left) throw new Error("componente izquierdo");
    const handles = componentCubicHandles(left, index);
    expect(handles).toHaveLength(2);
    expect(handles[0]).toMatchObject({
      boundaryId: "boundary-1",
      side: "start",
      nodeId: "n1",
      point: { x: 44, y: 10 },
    });
    expect(handles[1]).toMatchObject({
      boundaryId: "boundary-1",
      side: "end",
      nodeId: "n2",
      point: { x: 44, y: 40 },
    });
  });
});

describe("documento vectorial: geometría provisional", () => {
  it("mover un nodo compartido desplaza sus manijas y ambas regiones", () => {
    const document = documentWithCubicSharedBoundary();
    const index = indexVectorDocument(document);
    const provisional = applyProvisionalNodeMove(
      index,
      "n1",
      { x: 45, y: 5 },
      emptyProvisionalGeometry(),
    );
    const left = index.componentsById.get("comp-0-0");
    const right = index.componentsById.get("comp-1-0");
    if (!left || !right) throw new Error("componentes del fixture");

    const leftPath = buildComponentPath(left, index, provisional);
    const rightPath = buildComponentPath(right, index, provisional);
    expect(leftPath).toBe("M0 0 L45 5 C49 15 44 40 40 50 L0 50 Z");
    expect(rightPath).toBe("M40 50 C44 40 49 15 45 5 L80 0 L80 50 Z");
    // El documento original no se modifica.
    expect(buildComponentPath(left, index)).toBe(
      "M0 0 L40 0 C44 10 44 40 40 50 L0 50 Z",
    );
  });

  it("mover una manija de un límite compartido actualiza ambas regiones", () => {
    const document = documentWithCubicSharedBoundary();
    const index = indexVectorDocument(document);
    const provisional = applyProvisionalControlMove(
      "boundary-1",
      "start",
      { x: 50, y: 0 },
      emptyProvisionalGeometry(),
    );
    const left = index.componentsById.get("comp-0-0");
    const right = index.componentsById.get("comp-1-0");
    if (!left || !right) throw new Error("componentes del fixture");
    expect(buildComponentPath(left, index, provisional)).toBe(
      "M0 0 L40 0 C50 0 44 40 40 50 L0 50 Z",
    );
    expect(buildComponentPath(right, index, provisional)).toBe(
      "M40 50 C44 40 50 0 40 0 L80 0 L80 50 Z",
    );
  });
});

describe("documento vectorial: información y coordenadas", () => {
  it("describe tamaño, color y límites compartidos del componente", () => {
    const document = buildVectorFixtureDocument();
    const index = indexVectorDocument(document);
    const left = index.componentsById.get("comp-0-0");
    if (!left) throw new Error("componente izquierdo");
    const details = describeComponent(document, index, left);
    expect(details.widthMm).toBe(40);
    expect(details.heightMm).toBe(50);
    expect(details.sharedBoundaryCount).toBe(1);
    expect(details.childCount).toBe(0);
    expect(details.color?.id).toBe("color-0");
  });

  it("convierte entre escenario y milímetros del diseño", () => {
    const layout = { left: 10, top: 20, width: 200, height: 100 };
    const design = { widthMm: 100, heightMm: 50 };
    expect(stagePointToDesignMm(110, 70, layout, design)).toEqual({
      x: 50,
      y: 25,
    });
    expect(stagePointToDesignMm(5, 5, layout, design)).toBeNull();
    expect(clampStagePointToDesignMm(5, 5, layout, design)).toEqual({
      x: 0,
      y: 0,
    });
    expect(designMmToStagePoint({ x: 50, y: 25 }, layout, design)).toEqual({
      x: 110,
      y: 70,
    });
    expect(formatMmNumber(12.345678)).toBe("12.3457");
    expect(formatMmNumber(-0.00001)).toBe("0");
  });
});
