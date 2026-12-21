import type {
  BoundaryRef,
  PointMm,
  VectorBoundary,
  VectorComponent,
  VectorContour,
  VectorDocument,
  VectorNode,
} from "../../types/vector";

/** Fixture de prueba: dos regiones adyacentes y un anillo con hueco. */

function node(id: string, x: number, y: number): VectorNode {
  return { id, xMm: x, yMm: y, nodeType: "corner" };
}

function lineBoundary(
  id: string,
  startNodeId: string,
  endNodeId: string,
  uses: VectorBoundary["uses"],
): VectorBoundary {
  return {
    id,
    startNodeId,
    endNodeId,
    geometry: { type: "line" },
    uses,
    shared: new Set(uses.map((use) => use.componentId)).size > 1,
  };
}

function ring(
  boundaryRefs: BoundaryRef[],
  isHole: boolean,
  signedAreaMm2: number,
): VectorContour {
  return {
    boundaryRefs,
    isHole,
    signedAreaMm2,
    areaMm2: Math.abs(signedAreaMm2),
  };
}

function component(
  id: string,
  regionId: string,
  colorId: string,
  contours: VectorContour[],
  boundsMinMm: PointMm,
  boundsMaxMm: PointMm,
  areaMm2: number,
  nodeCount: number,
  holeCount: number,
): VectorComponent {
  return {
    id,
    regionId,
    colorId,
    contours,
    parentComponentId: null,
    boundsMinMm,
    boundsMaxMm,
    areaMm2,
    nodeCount,
    holeCount,
    state: "valid",
    issues: [],
  };
}

export function buildVectorFixtureDocument(): VectorDocument {
  const nodes: VectorNode[] = [
    node("n0", 0, 0),
    node("n1", 40, 0),
    node("n2", 40, 50),
    node("n3", 0, 50),
    node("n4", 80, 0),
    node("n5", 80, 50),
    node("n6", 84, 10),
    node("n7", 96, 10),
    node("n8", 96, 40),
    node("n9", 84, 40),
    node("n10", 88, 18),
    node("n11", 88, 32),
    node("n12", 92, 32),
    node("n13", 92, 18),
  ];

  const leftUse = (contourIndex: number, forward: boolean) => ({
    regionId: "region-0",
    componentId: "comp-0-0",
    contourIndex,
    forward,
  });
  const rightUse = (contourIndex: number, forward: boolean) => ({
    regionId: "region-1",
    componentId: "comp-1-0",
    contourIndex,
    forward,
  });
  const holeUse = (contourIndex: number, forward: boolean) => ({
    regionId: "region-0",
    componentId: "comp-0-1",
    contourIndex,
    forward,
  });

  const boundaries: VectorBoundary[] = [
    lineBoundary("boundary-0", "n0", "n1", [leftUse(0, true)]),
    lineBoundary("boundary-1", "n1", "n2", [
      leftUse(0, true),
      rightUse(0, false),
    ]),
    lineBoundary("boundary-2", "n2", "n3", [leftUse(0, true)]),
    lineBoundary("boundary-3", "n3", "n0", [leftUse(0, true)]),
    lineBoundary("boundary-4", "n1", "n4", [rightUse(0, true)]),
    lineBoundary("boundary-5", "n4", "n5", [rightUse(0, true)]),
    lineBoundary("boundary-6", "n5", "n2", [rightUse(0, true)]),
    lineBoundary("boundary-7", "n6", "n7", [holeUse(0, true)]),
    lineBoundary("boundary-8", "n7", "n8", [holeUse(0, true)]),
    lineBoundary("boundary-9", "n8", "n9", [holeUse(0, true)]),
    lineBoundary("boundary-10", "n9", "n6", [holeUse(0, true)]),
    lineBoundary("boundary-11", "n10", "n11", [holeUse(1, true)]),
    lineBoundary("boundary-12", "n11", "n12", [holeUse(1, true)]),
    lineBoundary("boundary-13", "n12", "n13", [holeUse(1, true)]),
    lineBoundary("boundary-14", "n13", "n10", [holeUse(1, true)]),
  ];

  const components: VectorComponent[] = [
    component(
      "comp-0-0",
      "region-0",
      "color-0",
      [
        ring(
          [
            { boundaryId: "boundary-0", forward: true },
            { boundaryId: "boundary-1", forward: true },
            { boundaryId: "boundary-2", forward: true },
            { boundaryId: "boundary-3", forward: true },
          ],
          false,
          2000,
        ),
      ],
      { x: 0, y: 0 },
      { x: 40, y: 50 },
      2000,
      4,
      0,
    ),
    component(
      "comp-1-0",
      "region-1",
      "color-1",
      [
        ring(
          [
            { boundaryId: "boundary-1", forward: false },
            { boundaryId: "boundary-4", forward: true },
            { boundaryId: "boundary-5", forward: true },
            { boundaryId: "boundary-6", forward: true },
          ],
          false,
          2000,
        ),
      ],
      { x: 40, y: 0 },
      { x: 80, y: 50 },
      2000,
      4,
      0,
    ),
    component(
      "comp-0-1",
      "region-0",
      "color-0",
      [
        ring(
          [
            { boundaryId: "boundary-7", forward: true },
            { boundaryId: "boundary-8", forward: true },
            { boundaryId: "boundary-9", forward: true },
            { boundaryId: "boundary-10", forward: true },
          ],
          false,
          360,
        ),
        ring(
          [
            { boundaryId: "boundary-11", forward: true },
            { boundaryId: "boundary-12", forward: true },
            { boundaryId: "boundary-13", forward: true },
            { boundaryId: "boundary-14", forward: true },
          ],
          true,
          56,
        ),
      ],
      { x: 84, y: 10 },
      { x: 96, y: 40 },
      304,
      8,
      1,
    ),
  ];

  return {
    id: "doc-img-fixture-r4",
    schemaVersion: 1,
    sourceId: "img-fixture",
    rasterRevision: 4,
    settings: {
      alphaThreshold: 128,
      fitMode: "spline",
      simplifyPx: 1.5,
      cornerThresholdDeg: 60,
      lengthThresholdPx: 4,
      spliceThresholdDeg: 45,
      vectorBaseVersion: "vtracer-1.0.0+cutout/exact-labels-v1",
    },
    transform: {
      rasterWidthPx: 200,
      rasterHeightPx: 100,
      designWidthMm: 100,
      designHeightMm: 50,
      hoopId: "hoop-100x100",
      hoopWidthMm: 100,
      hoopHeightMm: 100,
      designOffsetMm: { x: 0, y: 25 },
      scaleXMmPerPx: 0.5,
      scaleYMmPerPx: 0.5,
      flattenToleranceMm: 0.05,
    },
    palette: [
      {
        id: "color-0",
        r: 220,
        g: 30,
        b: 30,
        a: 255,
        rasterLabel: 0,
        displayOrder: 0,
        componentCount: 2,
      },
      {
        id: "color-1",
        r: 30,
        g: 60,
        b: 220,
        a: 255,
        rasterLabel: 1,
        displayOrder: 1,
        componentCount: 1,
      },
    ],
    regions: [
      {
        id: "region-0",
        colorId: "color-0",
        componentIds: ["comp-0-0", "comp-0-1"],
        boundsMinMm: { x: 0, y: 0 },
        boundsMaxMm: { x: 96, y: 50 },
        areaMm2: 2304,
        nodeCount: 12,
        componentCount: 2,
        holeCount: 1,
        warnings: [],
      },
      {
        id: "region-1",
        colorId: "color-1",
        componentIds: ["comp-1-0"],
        boundsMinMm: { x: 40, y: 0 },
        boundsMaxMm: { x: 80, y: 50 },
        areaMm2: 2000,
        nodeCount: 4,
        componentCount: 1,
        holeCount: 0,
        warnings: [],
      },
    ],
    components,
    nodes,
    boundaries,
    stats: {
      colorCount: 2,
      regionCount: 2,
      componentCount: 3,
      holeCount: 1,
      contourCount: 4,
      nodeCount: 14,
      boundaryCount: 15,
      sharedBoundaryCount: 1,
      totalAreaMm2: 4304,
      designAreaMm2: 5000,
      smallComponentCount: 0,
      topologicalProblemCount: 0,
      partialAlphaPixels: 0,
      excludedPartialAlphaPixels: 0,
      transparentPixels: 4000,
    },
    warnings: [],
    rasterValidation: {
      totalPixels: 20000,
      mismatchedPixels: 0,
      mismatchRatio: 0,
      colors: [
        {
          colorId: "color-0",
          rasterPixels: 7215,
          vectorPixels: 7215,
          matchingPixels: 7215,
          iou: 1,
          coverageDifference: 0,
          rasterComponents: 2,
          vectorComponents: 2,
          rasterHoles: 1,
          vectorHoles: 1,
        },
        {
          colorId: "color-1",
          rasterPixels: 6250,
          vectorPixels: 6250,
          matchingPixels: 6250,
          iou: 1,
          coverageDifference: 0,
          rasterComponents: 1,
          vectorComponents: 1,
          rasterHoles: 0,
          vectorHoles: 0,
        },
      ],
      checkedAgainstRevision: 4,
    },
    revision: 0,
  };
}

