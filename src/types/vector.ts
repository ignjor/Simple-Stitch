/** Contratos serializables del motor de vectorización (Rust ↔ React). */

export interface PointMm {
  x: number;
  y: number;
}

export interface VectorizeParams {
  alphaThreshold: number;
  hoopId: string | null;
  hoopWidthMm: number | null;
  hoopHeightMm: number | null;
  designWidthMm: number;
  designHeightMm: number;
  fitMode?: "pixel" | "polygon" | "spline";
  simplifyPx?: number;
  cornerThresholdDeg?: number;
}

export interface VectorColor {
  id: string;
  r: number;
  g: number;
  b: number;
  a: number;
  /** Índice del color en la paleta visible del procesamiento raster. */
  rasterLabel: number;
  displayOrder: number;
  componentCount: number;
}

export type VectorNodeType = "corner" | "smooth";

export interface VectorNode {
  id: string;
  xMm: number;
  yMm: number;
  nodeType: VectorNodeType;
}

export type BoundaryGeometry =
  | { type: "line" }
  | { type: "cubic"; c1: PointMm; c2: PointMm };

export interface BoundaryUse {
  regionId: string;
  componentId: string;
  contourIndex: number;
  forward: boolean;
}

export interface VectorBoundary {
  id: string;
  startNodeId: string;
  endNodeId: string;
  geometry: BoundaryGeometry;
  uses: BoundaryUse[];
  shared: boolean;
}

export interface BoundaryRef {
  boundaryId: string;
  forward: boolean;
}

export interface VectorContour {
  boundaryRefs: BoundaryRef[];
  isHole: boolean;
  signedAreaMm2: number;
  areaMm2: number;
}

export type VectorComponentState = "valid" | "warning";

export interface VectorComponent {
  id: string;
  regionId: string;
  colorId: string;
  contours: VectorContour[];
  parentComponentId: string | null;
  boundsMinMm: PointMm;
  boundsMaxMm: PointMm;
  areaMm2: number;
  nodeCount: number;
  holeCount: number;
  state: VectorComponentState;
  issues: string[];
}

export interface VectorRegion {
  id: string;
  colorId: string;
  componentIds: string[];
  boundsMinMm: PointMm;
  boundsMaxMm: PointMm;
  areaMm2: number;
  nodeCount: number;
  componentCount: number;
  holeCount: number;
  warnings: string[];
}

export interface VectorColorComparison {
  colorId: string;
  rasterPixels: number;
  vectorPixels: number;
  matchingPixels: number;
  iou: number;
  coverageDifference: number;
  rasterComponents: number;
  vectorComponents: number;
  rasterHoles: number;
  vectorHoles: number;
}

export interface RasterValidation {
  totalPixels: number;
  mismatchedPixels: number;
  mismatchRatio: number;
  colors: VectorColorComparison[];
  checkedAgainstRevision: number;
}

export interface VectorStats {
  colorCount: number;
  regionCount: number;
  componentCount: number;
  holeCount: number;
  contourCount: number;
  nodeCount: number;
  boundaryCount: number;
  sharedBoundaryCount: number;
  totalAreaMm2: number;
  designAreaMm2: number;
  smallComponentCount: number;
  topologicalProblemCount: number;
  partialAlphaPixels: number;
  excludedPartialAlphaPixels: number;
  transparentPixels: number;
}

export interface VectorWarning {
  code: string;
  message: string;
  componentId: string | null;
  colorId: string | null;
}

export interface VectorizationSettings {
  alphaThreshold: number;
  fitMode: string;
  simplifyPx: number;
  cornerThresholdDeg: number;
  lengthThresholdPx: number;
  spliceThresholdDeg: number;
  vectorBaseVersion: string;
}

export interface RasterToDesignTransform {
  rasterWidthPx: number;
  rasterHeightPx: number;
  designWidthMm: number;
  designHeightMm: number;
  hoopId: string | null;
  hoopWidthMm: number | null;
  hoopHeightMm: number | null;
  designOffsetMm: PointMm;
  scaleXMmPerPx: number;
  scaleYMmPerPx: number;
  flattenToleranceMm: number;
}

export interface VectorDocument {
  id: string;
  schemaVersion: number;
  sourceId: string;
  rasterRevision: number;
  settings: VectorizationSettings;
  transform: RasterToDesignTransform;
  palette: VectorColor[];
  regions: VectorRegion[];
  components: VectorComponent[];
  nodes: VectorNode[];
  boundaries: VectorBoundary[];
  stats: VectorStats;
  warnings: VectorWarning[];
  rasterValidation: RasterValidation;
  revision: number;
}

export interface VectorEnvelope {
  sourceId: string;
  document: VectorDocument | null;
  stale: boolean;
  canUndo: boolean;
  canRedo: boolean;
  rasterRevision: number | null;
}

export interface VectorizeResult extends VectorEnvelope {
  requestId: number;
  applied: boolean;
}

export interface VectorEditResult extends VectorEnvelope {
  changed: boolean;
}

export interface VectorInputInfo {
  ready: boolean;
  blockers: string[];
  rasterRevision: number | null;
  rasterWidth: number;
  rasterHeight: number;
  paletteColorCount: number;
  hasTransparency: boolean;
  partialAlphaPixels: number;
  fullyTransparentPixels: number;
}

export type ControlSide = "start" | "end";

/** Operaciones atómicas que acepta el backend (`type` en camelCase). */
export type VectorEditOperation =
  | { type: "deleteComponent"; componentId: string }
  | { type: "assignColor"; componentId: string; colorId: string }
  | { type: "moveNode"; nodeId: string; xMm: number; yMm: number }
  | {
      type: "moveControl";
      boundaryId: string;
      side: ControlSide;
      xMm: number;
      yMm: number;
    }
  | { type: "setNodeType"; nodeId: string; nodeType: VectorNodeType };
