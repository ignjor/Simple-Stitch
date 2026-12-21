import type {
  BoundaryGeometry,
  ControlSide,
  PointMm,
  VectorBoundary,
  VectorColor,
  VectorComponent,
  VectorDocument,
  VectorNode,
} from "../types/vector";
import type { ImageLayout } from "../utils/viewport";

/** Índices de acceso rápido sobre el documento vectorial. */
export interface VectorGeometryIndex {
  nodesById: Map<string, VectorNode>;
  boundariesById: Map<string, VectorBoundary>;
  componentsById: Map<string, VectorComponent>;
  colorsById: Map<string, VectorColor>;
}

export function indexVectorDocument(doc: VectorDocument): VectorGeometryIndex {
  return {
    nodesById: new Map(doc.nodes.map((node) => [node.id, node])),
    boundariesById: new Map(doc.boundaries.map((boundary) => [boundary.id, boundary])),
    componentsById: new Map(doc.components.map((component) => [component.id, component])),
    colorsById: new Map(doc.palette.map((color) => [color.id, color])),
  };
}

/**
 * Cambios provisionales de geometría durante un arrastre. Solo existen en el
 * frontend hasta que el usuario suelta; entonces se confirman en Rust con una
 * única operación atómica.
 */
export interface ProvisionalGeometry {
  nodes: Record<string, PointMm>;
  controls: Record<string, { start?: PointMm; end?: PointMm }>;
}

export function emptyProvisionalGeometry(): ProvisionalGeometry {
  return { nodes: {}, controls: {} };
}

interface ResolvedBoundary {
  from: PointMm;
  to: PointMm;
  cubic: { c1: PointMm; c2: PointMm } | null;
}

function nodePoint(
  index: VectorGeometryIndex,
  nodeId: string,
  provisional?: ProvisionalGeometry,
): PointMm {
  const override = provisional?.nodes[nodeId];
  if (override) return override;
  const node = index.nodesById.get(nodeId);
  return node ? { x: node.xMm, y: node.yMm } : { x: 0, y: 0 };
}

function controlPoints(
  boundary: VectorBoundary,
  provisional?: ProvisionalGeometry,
): { c1: PointMm; c2: PointMm } | null {
  const geometry: BoundaryGeometry = boundary.geometry;
  if (geometry.type !== "cubic") return null;
  const override = provisional?.controls[boundary.id];
  return {
    c1: override?.start ?? geometry.c1,
    c2: override?.end ?? geometry.c2,
  };
}

function resolveBoundary(
  index: VectorGeometryIndex,
  boundary: VectorBoundary,
  forward: boolean,
  provisional?: ProvisionalGeometry,
): ResolvedBoundary {
  const startPoint = nodePoint(index, boundary.startNodeId, provisional);
  const endPoint = nodePoint(index, boundary.endNodeId, provisional);
  const cubic = controlPoints(boundary, provisional);
  if (forward) {
    return { from: startPoint, to: endPoint, cubic };
  }
  return {
    from: endPoint,
    to: startPoint,
    cubic: cubic ? { c1: cubic.c2, c2: cubic.c1 } : null,
  };
}

/** Formatea una coordenada en milímetros con 4 decimales como máximo. */
export function formatMmNumber(value: number): string {
  if (!Number.isFinite(value)) return "0";
  const rounded = Math.round(value * 10000) / 10000;
  return Object.is(rounded, -0) ? "0" : `${rounded}`;
}

function samePoint(a: PointMm, b: PointMm): boolean {
  return Math.abs(a.x - b.x) <= 1e-6 && Math.abs(a.y - b.y) <= 1e-6;
}

/**
 * Construye el atributo `d` de un componente a partir de sus contornos y
 * límites tipados. El sentido de recorrido de cada límite compartido se
 * respeta y la regla de relleno es `nonzero` (exteriores y huecos tienen
 * orientaciones opuestas).
 */
export function buildComponentPath(
  component: VectorComponent,
  index: VectorGeometryIndex,
  provisional?: ProvisionalGeometry,
): string {
  const commands: string[] = [];
  for (const contour of component.contours) {
    if (contour.boundaryRefs.length === 0) continue;
    const firstRef = contour.boundaryRefs[0];
    const firstBoundary = index.boundariesById.get(firstRef.boundaryId);
    if (!firstBoundary) continue;
    const startNodeId = firstRef.forward
      ? firstBoundary.startNodeId
      : firstBoundary.endNodeId;
    const start = nodePoint(index, startNodeId, provisional);
    commands.push(`M${formatMmNumber(start.x)} ${formatMmNumber(start.y)}`);
    contour.boundaryRefs.forEach((reference, referenceIndex) => {
      const boundary = index.boundariesById.get(reference.boundaryId);
      if (!boundary) return;
      const resolved = resolveBoundary(
        index,
        boundary,
        reference.forward,
        provisional,
      );
      const isLast = referenceIndex === contour.boundaryRefs.length - 1;
      if (isLast && !resolved.cubic && samePoint(resolved.to, start)) {
        // El cierre `Z` ya traza este último tramo recto hasta el inicio.
        return;
      }
      if (resolved.cubic) {
        const { c1, c2 } = resolved.cubic;
        commands.push(
          `C${formatMmNumber(c1.x)} ${formatMmNumber(c1.y)} ${formatMmNumber(c2.x)} ${formatMmNumber(c2.y)} ${formatMmNumber(resolved.to.x)} ${formatMmNumber(resolved.to.y)}`,
        );
      } else {
        commands.push(
          `L${formatMmNumber(resolved.to.x)} ${formatMmNumber(resolved.to.y)}`,
        );
      }
    });
    commands.push("Z");
  }
  return commands.join(" ");
}

/** Nodos distintos que forman parte de los contornos de un componente. */
export function componentNodes(
  component: VectorComponent,
  index: VectorGeometryIndex,
): VectorNode[] {
  const seen = new Set<string>();
  const nodes: VectorNode[] = [];
  for (const contour of component.contours) {
    for (const reference of contour.boundaryRefs) {
      const boundary = index.boundariesById.get(reference.boundaryId);
      if (!boundary) continue;
      for (const nodeId of [boundary.startNodeId, boundary.endNodeId]) {
        if (seen.has(nodeId)) continue;
        seen.add(nodeId);
        const node = index.nodesById.get(nodeId);
        if (node) nodes.push(node);
      }
    }
  }
  return nodes;
}

/** Manija Bézier asociada a un nodo concreto de un límite cúbico. */
export interface ResolvedHandle {
  boundaryId: string;
  side: ControlSide;
  nodeId: string;
  point: PointMm;
}

/**
 * Manijas Bézier de los límites usados por un componente. Un límite
 * compartido aparece una sola vez, con su nodo inicial y final.
 */
export function componentCubicHandles(
  component: VectorComponent,
  index: VectorGeometryIndex,
  provisional?: ProvisionalGeometry,
): ResolvedHandle[] {
  const seen = new Set<string>();
  const handles: ResolvedHandle[] = [];
  for (const contour of component.contours) {
    for (const reference of contour.boundaryRefs) {
      const boundary = index.boundariesById.get(reference.boundaryId);
      if (!boundary || seen.has(boundary.id)) continue;
      seen.add(boundary.id);
      const cubic = controlPoints(boundary, provisional);
      if (!cubic) continue;
      handles.push({
        boundaryId: boundary.id,
        side: "start",
        nodeId: boundary.startNodeId,
        point: cubic.c1,
      });
      handles.push({
        boundaryId: boundary.id,
        side: "end",
        nodeId: boundary.endNodeId,
        point: cubic.c2,
      });
    }
  }
  return handles;
}

/**
 * Desplazamiento provisional de un nodo: mueve el anclaje y traslada las
 * manijas Bézier adyacentes con el mismo delta, igual que confirma Rust.
 */
export function applyProvisionalNodeMove(
  index: VectorGeometryIndex,
  nodeId: string,
  target: PointMm,
  base: ProvisionalGeometry = emptyProvisionalGeometry(),
): ProvisionalGeometry {
  const current = nodePoint(index, nodeId, base);
  const deltaX = target.x - current.x;
  const deltaY = target.y - current.y;
  const nodes = { ...base.nodes, [nodeId]: target };
  const controls = { ...base.controls };
  for (const boundary of index.boundariesById.values()) {
    if (boundary.geometry.type !== "cubic") continue;
    const touchesStart = boundary.startNodeId === nodeId;
    const touchesEnd = boundary.endNodeId === nodeId;
    if (!touchesStart && !touchesEnd) continue;
    const existing = controls[boundary.id] ?? {};
    const c1 = existing.start ?? boundary.geometry.c1;
    const c2 = existing.end ?? boundary.geometry.c2;
    controls[boundary.id] = {
      start: touchesStart ? { x: c1.x + deltaX, y: c1.y + deltaY } : existing.start,
      end: touchesEnd ? { x: c2.x + deltaX, y: c2.y + deltaY } : existing.end,
    };
  }
  return { nodes, controls };
}

/** Cambio provisional de una manija Bézier concreta. */
export function applyProvisionalControlMove(
  boundaryId: string,
  side: ControlSide,
  target: PointMm,
  base: ProvisionalGeometry = emptyProvisionalGeometry(),
): ProvisionalGeometry {
  const existing = base.controls[boundaryId] ?? {};
  return {
    nodes: base.nodes,
    controls: {
      ...base.controls,
      [boundaryId]: { ...existing, [side]: target },
    },
  };
}

/** Datos legibles de un componente para el panel de información. */
export interface ComponentDetails {
  color: VectorColor | null;
  widthMm: number;
  heightMm: number;
  sharedBoundaryCount: number;
  childCount: number;
}

export function describeComponent(
  doc: VectorDocument,
  index: VectorGeometryIndex,
  component: VectorComponent,
): ComponentDetails {
  const color = index.colorsById.get(component.colorId) ?? null;
  const boundaryIds = new Set<string>();
  for (const contour of component.contours) {
    for (const reference of contour.boundaryRefs) {
      boundaryIds.add(reference.boundaryId);
    }
  }
  let sharedBoundaryCount = 0;
  for (const boundaryId of boundaryIds) {
    if (index.boundariesById.get(boundaryId)?.shared) sharedBoundaryCount += 1;
  }
  const childCount = doc.components.filter(
    (other) => other.parentComponentId === component.id,
  ).length;
  return {
    color,
    widthMm: Math.max(0, component.boundsMaxMm.x - component.boundsMinMm.x),
    heightMm: Math.max(0, component.boundsMaxMm.y - component.boundsMinMm.y),
    sharedBoundaryCount,
    childCount,
  };
}

/** Punto de escenario → milímetros del diseño; `null` si queda fuera. */
export function stagePointToDesignMm(
  stageX: number,
  stageY: number,
  layout: ImageLayout,
  design: { widthMm: number; heightMm: number },
): PointMm | null {
  if (!(layout.width > 0) || !(layout.height > 0)) return null;
  if (!(design.widthMm > 0) || !(design.heightMm > 0)) return null;
  const nx = (stageX - layout.left) / layout.width;
  const ny = (stageY - layout.top) / layout.height;
  if (nx < 0 || nx > 1 || ny < 0 || ny > 1) return null;
  return { x: nx * design.widthMm, y: ny * design.heightMm };
}

/** Igual que `stagePointToDesignMm`, acotado al área del diseño. */
export function clampStagePointToDesignMm(
  stageX: number,
  stageY: number,
  layout: ImageLayout,
  design: { widthMm: number; heightMm: number },
): PointMm {
  if (!(layout.width > 0) || !(layout.height > 0)) return { x: 0, y: 0 };
  const nx = Math.min(1, Math.max(0, (stageX - layout.left) / layout.width));
  const ny = Math.min(1, Math.max(0, (stageY - layout.top) / layout.height));
  return { x: nx * design.widthMm, y: ny * design.heightMm };
}

/** Milímetros del diseño → coordenadas del escenario (CSS px). */
export function designMmToStagePoint(
  point: PointMm,
  layout: ImageLayout,
  design: { widthMm: number; heightMm: number },
): { x: number; y: number } {
  const nx = design.widthMm > 0 ? point.x / design.widthMm : 0;
  const ny = design.heightMm > 0 ? point.y / design.heightMm : 0;
  return {
    x: layout.left + nx * layout.width,
    y: layout.top + ny * layout.height,
  };
}
