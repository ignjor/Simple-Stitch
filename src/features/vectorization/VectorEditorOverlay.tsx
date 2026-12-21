import type {
  ProvisionalGeometry,
  ResolvedHandle,
  VectorGeometryIndex,
} from "../../domain/vectorDocument";
import type { VectorNode } from "../../types/vector";

interface VectorEditorOverlayProps {
  index: VectorGeometryIndex;
  nodes: VectorNode[];
  handles: ResolvedHandle[];
  provisional: ProvisionalGeometry | null;
  selectedNodeId: string | null;
  nodeRadiusMm: number;
  handleRadiusMm: number;
}

/**
 * Overlay discreto de edición: nodos del componente seleccionado y manijas
 * Bézier de sus límites cúbicos. Solo aparece en modo edición.
 *
 * Las esquinas se dibujan como rombos y las curvas suaves como círculos, de
 * modo que el tipo de nodo no depende únicamente del color.
 */
export default function VectorEditorOverlay({
  index,
  nodes,
  handles,
  provisional,
  selectedNodeId,
  nodeRadiusMm,
  handleRadiusMm,
}: VectorEditorOverlayProps) {
  return (
    <g className="vector-editor">
      {handles.map((handle) => {
        const override = provisional?.nodes[handle.nodeId];
        const nodeRecord = index.nodesById.get(handle.nodeId);
        const anchor =
          override ??
          (nodeRecord ? { x: nodeRecord.xMm, y: nodeRecord.yMm } : null);
        if (!anchor) return null;
        return (
          <g key={`${handle.boundaryId}-${handle.side}`}>
            <line
              className="vector-editor__handle-line"
              x1={anchor.x}
              y1={anchor.y}
              x2={handle.point.x}
              y2={handle.point.y}
            />
            <circle
              className="vector-editor__handle"
              data-handle-id={handle.boundaryId}
              data-handle-side={handle.side}
              cx={handle.point.x}
              cy={handle.point.y}
              r={handleRadiusMm}
            />
          </g>
        );
      })}
      {nodes.map((node) => {
        const point = provisional?.nodes[node.id] ?? {
          x: node.xMm,
          y: node.yMm,
        };
        const selected = node.id === selectedNodeId;
        if (node.nodeType === "smooth") {
          return (
            <circle
              key={node.id}
              className={`vector-editor__node${selected ? " is-selected" : ""}`}
              data-node-id={node.id}
              cx={point.x}
              cy={point.y}
              r={nodeRadiusMm}
            />
          );
        }
        return (
          <rect
            key={node.id}
            className={`vector-editor__node vector-editor__node--corner${
              selected ? " is-selected" : ""
            }`}
            data-node-id={node.id}
            x={point.x - nodeRadiusMm}
            y={point.y - nodeRadiusMm}
            width={nodeRadiusMm * 2}
            height={nodeRadiusMm * 2}
            transform={`rotate(45 ${point.x} ${point.y})`}
          />
        );
      })}
    </g>
  );
}
