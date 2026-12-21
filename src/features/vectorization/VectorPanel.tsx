import { useMemo } from "react";

import {
  describeComponent,
  indexVectorDocument,
} from "../../domain/vectorDocument";
import type { VectorDocument, VectorNodeType } from "../../types/vector";
import { formatDecimal, formatMillimeters, rgbToHex } from "../../utils/format";

interface VectorPanelProps {
  document: VectorDocument;
  editable: boolean;
  selectedComponentId: string | null;
  selectedNodeId: string | null;
  editMode: boolean;
  isBusy: boolean;
  onToggleEditMode: () => void;
  onSelectColorForComponent: (colorId: string) => void;
  onDeleteComponent: () => void;
  onSetNodeType: (nodeType: VectorNodeType) => void;
}

/**
 * Panel lateral del documento vectorial: paleta con reasignación de color,
 * propiedades de la región seleccionada, edición de nodos, limpieza manual,
 * estadísticas reales y advertencias de calidad.
 */
export default function VectorPanel({
  document,
  editable,
  selectedComponentId,
  selectedNodeId,
  editMode,
  isBusy,
  onToggleEditMode,
  onSelectColorForComponent,
  onDeleteComponent,
  onSetNodeType,
}: VectorPanelProps) {
  const index = useMemo(() => indexVectorDocument(document), [document]);
  const component = selectedComponentId
    ? index.componentsById.get(selectedComponentId) ?? null
    : null;
  const details = component ? describeComponent(document, index, component) : null;
  const selectedNode = selectedNodeId
    ? index.nodesById.get(selectedNodeId) ?? null
    : null;
  const selectedColorHex = details?.color ? rgbToHex(details.color) : null;
  const stats = document.stats;
  const validation = document.rasterValidation;
  const worstIou = validation.colors.reduce(
    (minimum, color) => Math.min(minimum, color.iou),
    1,
  );
  const matchPercent = Math.round((1 - validation.mismatchRatio) * 1000) / 10;

  return (
    <>
      <section className="card vector-panel" aria-labelledby="vector-properties-heading">
        <header className="vector-panel__head">
          <h2 className="vector-panel__title" id="vector-properties-heading">
            Propiedades del vector
          </h2>
          <p className="field__hint">
            Documento v{document.revision} · raster r{document.rasterRevision} ·{" "}
            {document.settings.vectorBaseVersion}
          </p>
        </header>
        <div className="vector-panel__body">
          <div className="vector-panel__group">
            <h3 className="vector-panel__subtitle">Paleta del documento</h3>
            <ul className="vector-palette">
              {document.palette.map((color) => {
                const hex = rgbToHex(color);
                const isCurrent = component?.colorId === color.id;
                const assignable =
                  Boolean(component) && editable && !isCurrent && !isBusy;
                return (
                  <li key={color.id}>
                    <button
                      type="button"
                      className={`vector-palette__item${
                        isCurrent ? " is-current" : ""
                      }`}
                      aria-pressed={isCurrent}
                      disabled={!assignable}
                      title={
                        assignable
                          ? `Asignar ${hex} al componente seleccionado`
                          : undefined
                      }
                      onClick={() => onSelectColorForComponent(color.id)}
                    >
                      <span
                        className="vector-palette__swatch"
                        style={{ backgroundColor: hex }}
                        aria-hidden="true"
                      />
                      <span className="mono">{hex}</span>
                      <span className="vector-palette__count">
                        {color.componentCount}
                      </span>
                    </button>
                  </li>
                );
              })}
            </ul>
            <p className="field__hint">
              Selecciona una región y elige otro color de la paleta para
              reasignarla sin cambiar su geometría.
            </p>
          </div>

          <div className="vector-panel__group">
            <h3 className="vector-panel__subtitle">Región seleccionada</h3>
            {!component || !details ? (
              <p className="field__hint">
                Haz clic sobre una región del vector para consultar su área,
                tamaño y nodos, o para editarla.
              </p>
            ) : (
              <>
                <dl className="vector-facts">
                  <div>
                    <dt>Componente</dt>
                    <dd>{component.id}</dd>
                  </div>
                  <div>
                    <dt>Color</dt>
                    <dd>
                      <span
                        className="vector-palette__swatch"
                        style={{ backgroundColor: selectedColorHex ?? "transparent" }}
                        aria-hidden="true"
                      />
                      <span className="mono">{selectedColorHex}</span>
                    </dd>
                  </div>
                  <div>
                    <dt>Área</dt>
                    <dd>{formatDecimal(component.areaMm2, 2)} mm²</dd>
                  </div>
                  <div>
                    <dt>Tamaño</dt>
                    <dd>
                      {formatMillimeters(details.widthMm)} ×{" "}
                      {formatMillimeters(details.heightMm)}
                    </dd>
                  </div>
                  <div>
                    <dt>Nodos</dt>
                    <dd>{component.nodeCount}</dd>
                  </div>
                  <div>
                    <dt>Huecos</dt>
                    <dd>{component.holeCount}</dd>
                  </div>
                  <div>
                    <dt>Límites compartidos</dt>
                    <dd>{details.sharedBoundaryCount}</dd>
                  </div>
                  <div>
                    <dt>Estado</dt>
                    <dd>{component.state === "valid" ? "Válido" : "Con avisos"}</dd>
                  </div>
                </dl>
                {component.issues.length > 0 && (
                  <ul className="vector-warnings">
                    {component.issues.map((issue) => (
                      <li key={issue}>{issue}</li>
                    ))}
                  </ul>
                )}

                <div className="vector-panel__actions">
                  <button
                    type="button"
                    className="btn btn--secondary btn--sm"
                    aria-pressed={editMode}
                    disabled={!editable || isBusy}
                    onClick={onToggleEditMode}
                  >
                    {editMode ? "Salir de edición de nodos" : "Editar nodos"}
                  </button>
                  <button
                    type="button"
                    className="btn btn--danger-quiet btn--sm"
                    disabled={!editable || isBusy}
                    onClick={onDeleteComponent}
                  >
                    Eliminar componente
                  </button>
                </div>

                {editMode && (
                  <div className="vector-panel__node">
                    {selectedNode ? (
                      <>
                        <p className="field__hint">
                          Nodo {selectedNode.id}:{" "}
                          {selectedNode.nodeType === "corner"
                            ? "esquina"
                            : "curva suave"}
                        </p>
                        <button
                          type="button"
                          className="btn btn--secondary btn--sm"
                          disabled={!editable || isBusy}
                          onClick={() =>
                            onSetNodeType(
                              selectedNode.nodeType === "corner"
                                ? "smooth"
                                : "corner",
                            )
                          }
                        >
                          {selectedNode.nodeType === "corner"
                            ? "Convertir en curva suave"
                            : "Convertir en esquina"}
                        </button>
                      </>
                    ) : (
                      <p className="field__hint">
                        Haz clic en un nodo del componente para cambiar su tipo
                        entre esquina y curva suave.
                      </p>
                    )}
                  </div>
                )}
              </>
            )}
          </div>
        </div>
      </section>

      <section className="card vector-panel" aria-labelledby="vector-quality-heading">
        <header className="vector-panel__head">
          <h2 className="vector-panel__title" id="vector-quality-heading">
            Calidad del resultado
          </h2>
          <p className="field__hint">
            Comparación con el raster de origen en la revisión r
            {validation.checkedAgainstRevision}.
          </p>
        </header>
        <div className="vector-panel__body">
          <dl className="vector-stats">
            <div>
              <dt>Colores vectorizados</dt>
              <dd>{stats.colorCount}</dd>
            </div>
            <div>
              <dt>Regiones</dt>
              <dd>{stats.regionCount}</dd>
            </div>
            <div>
              <dt>Componentes</dt>
              <dd>{stats.componentCount}</dd>
            </div>
            <div>
              <dt>Huecos detectados</dt>
              <dd>{stats.holeCount}</dd>
            </div>
            <div>
              <dt>Contornos</dt>
              <dd>{stats.contourCount}</dd>
            </div>
            <div>
              <dt>Nodos</dt>
              <dd>{stats.nodeCount}</dd>
            </div>
            <div>
              <dt>Límites compartidos</dt>
              <dd>{stats.sharedBoundaryCount}</dd>
            </div>
            <div>
              <dt>Área total del diseño</dt>
              <dd>{formatDecimal(stats.totalAreaMm2, 2)} mm²</dd>
            </div>
            <div>
              <dt>Área del documento</dt>
              <dd>{formatDecimal(stats.designAreaMm2, 2)} mm²</dd>
            </div>
            <div>
              <dt>Componentes pequeños</dt>
              <dd>{stats.smallComponentCount}</dd>
            </div>
            <div>
              <dt>Problemas topológicos</dt>
              <dd>{stats.topologicalProblemCount}</dd>
            </div>
            <div>
              <dt>Píxeles semitransparentes</dt>
              <dd>
                {stats.partialAlphaPixels}
                {stats.excludedPartialAlphaPixels > 0
                  ? ` (${stats.excludedPartialAlphaPixels} fuera)`
                  : ""}
              </dd>
            </div>
          </dl>

          <p className="vector-panel__validation">
            Coincidencia raster: <strong>{formatDecimal(matchPercent, 1)} %</strong>{" "}
            · {validation.mismatchedPixels} píxeles distintos de{" "}
            {validation.totalPixels} · IoU mínimo por color{" "}
            {formatDecimal(worstIou, 3)}.
          </p>

          {document.warnings.length === 0 ? (
            <p className="field__hint">
              Sin advertencias de calidad: colores exactos, huecos conservados y
              geometría validada.
            </p>
          ) : (
            <ul className="vector-warnings" aria-label="Advertencias de calidad">
              {document.warnings.map((warning, index) => (
                <li key={`${warning.code}-${warning.componentId ?? index}`}>
                  {warning.message}
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>
    </>
  );
}

