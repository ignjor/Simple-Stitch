import { useState } from "react";
import { Link } from "react-router";
import { ArrowLeft, LoaderCircle, Redo2, Undo2 } from "lucide-react";

import type { DesignSize } from "../../utils/geometry";
import type { UiError } from "../../types/errors";
import type {
  ControlSide,
  PointMm,
  VectorDocument,
  VectorInputInfo,
  VectorNodeType,
} from "../../types/vector";
import { formatArea, formatDimensionsPx } from "../../utils/format";
import VectorPanel from "./VectorPanel";
import VectorStage, { type VectorViewMode } from "./VectorStage";
import "../../styles/vectorization.css";

const VIEW_MODES: Array<{ id: VectorViewMode; label: string }> = [
  { id: "vector", label: "Vector" },
  { id: "raster", label: "Raster" },
  { id: "overlay", label: "Superponer" },
];

export interface VectorizationViewProps {
  hoopName: string;
  designSize: DesignSize;
  document: VectorDocument | null;
  /** Preview raster de la misma revisión; `null` si el documento está obsoleto. */
  rasterUrl: string | null;
  outdated: boolean;
  stale: boolean;
  designChanged: boolean;
  canUndo: boolean;
  canRedo: boolean;
  inputInfo: VectorInputInfo | null;
  isLoadingInput: boolean;
  isVectorizing: boolean;
  error: UiError | null;
  selectedComponentId: string | null;
  selectedNodeId: string | null;
  editMode: boolean;
  alphaThreshold: number;
  onAlphaThresholdChange: (value: number) => void;
  onVectorize: () => void;
  onClearError: () => void;
  onUndo: () => void;
  onRedo: () => void;
  onSelectComponent: (componentId: string | null) => void;
  onSelectNode: (nodeId: string | null) => void;
  onToggleEditMode: () => void;
  onCommitNodeMove: (nodeId: string, point: PointMm) => Promise<boolean>;
  onCommitControlMove: (
    boundaryId: string,
    side: ControlSide,
    point: PointMm,
  ) => Promise<boolean>;
  onSelectColorForComponent: (colorId: string) => void;
  onDeleteComponent: () => void;
  onSetNodeType: (nodeType: VectorNodeType) => void;
}

/**
 * Vista de la etapa de vectorización: visor SVG, comparación raster/vector,
 * edición y paneles de entrada, propiedades y calidad. No accede a stores ni
 * a Tauri; toda la interacción llega por props.
 */
export default function VectorizationView({
  hoopName,
  designSize,
  document,
  rasterUrl,
  outdated,
  stale,
  designChanged,
  canUndo,
  canRedo,
  inputInfo,
  isLoadingInput,
  isVectorizing,
  error,
  selectedComponentId,
  selectedNodeId,
  editMode,
  alphaThreshold,
  onAlphaThresholdChange,
  onVectorize,
  onClearError,
  onUndo,
  onRedo,
  onSelectComponent,
  onSelectNode,
  onToggleEditMode,
  onCommitNodeMove,
  onCommitControlMove,
  onSelectColorForComponent,
  onDeleteComponent,
  onSetNodeType,
}: VectorizationViewProps) {
  const [viewMode, setViewMode] = useState<VectorViewMode>("vector");
  const [overlayOpacity, setOverlayOpacity] = useState(0.45);
  const editable = Boolean(document) && !outdated && !isVectorizing;
  const inputReady = inputInfo?.ready ?? false;

  const stageHint = isVectorizing
    ? "Vectorizando el resultado procesado…"
    : document
      ? ""
      : inputReady
        ? "Pulsa «Vectorizar» para generar las regiones vectoriales."
        : "Completa la preparación en Procesamiento para vectorizar.";

  return (
    <div className="vector-page">
      <header className="page-head">
        <div>
          <h1 className="page-head__title">Vectorizar resultado</h1>
          <p className="page-head__text">
            Convierte el resultado procesado en regiones vectoriales editables
            por color, medidas en milímetros del diseño.
          </p>
        </div>
        <div className="page-actions">
          <Link to="/nuevo-proyecto/bastidor" className="btn btn--secondary">
            <ArrowLeft size={15} aria-hidden="true" />
            Volver al bastidor
          </Link>
          <button
            type="button"
            className="btn btn--primary"
            disabled={isVectorizing || !inputReady}
            aria-busy={isVectorizing}
            onClick={onVectorize}
          >
            {isVectorizing ? (
              <>
                <LoaderCircle size={15} className="vector-spin" aria-hidden="true" />
                Vectorizando…
              </>
            ) : document ? (
              "Volver a vectorizar"
            ) : (
              "Vectorizar"
            )}
          </button>
        </div>
      </header>

      {outdated && (
        <div className="banner banner--warning" role="status">
          {stale || !designChanged
            ? "El resultado raster cambió desde la última vectorización. El documento mostrado está desactualizado: vuelve a vectorizar antes de editarlo o de compararlo con el raster."
            : "El bastidor o el tamaño del diseño cambiaron desde la última vectorización. Vuelve a vectorizar antes de editar el documento."}
        </div>
      )}

      {error && (
        <div className="banner banner--error" role="alert">
          <span>{error.message}</span>
          <button
            type="button"
            className="btn btn--ghost btn--sm"
            onClick={onClearError}
          >
            Descartar aviso
          </button>
        </div>
      )}

      <div className="vector-layout">
        <section className="card vector-stage-card" aria-label="Visor vectorial">
          <div className="vector-toolbar">
            <div className="segmented" role="group" aria-label="Modo de vista">
              {VIEW_MODES.map((mode) => {
                const disabled = !document || (mode.id !== "vector" && outdated);
                return (
                  <button
                    key={mode.id}
                    type="button"
                    className={`segmented__button${
                      viewMode === mode.id ? " is-active" : ""
                    }`}
                    aria-pressed={viewMode === mode.id}
                    disabled={disabled}
                    onClick={() => setViewMode(mode.id)}
                  >
                    {mode.label}
                  </button>
                );
              })}
            </div>
            <div className="vector-toolbar__history">
              <button
                type="button"
                className="btn btn--ghost btn--icon"
                aria-label="Deshacer cambio vectorial"
                title="Deshacer"
                disabled={!canUndo || !editable}
                onClick={onUndo}
              >
                <Undo2 size={15} aria-hidden="true" />
              </button>
              <button
                type="button"
                className="btn btn--ghost btn--icon"
                aria-label="Rehacer cambio vectorial"
                title="Rehacer"
                disabled={!canRedo || !editable}
                onClick={onRedo}
              >
                <Redo2 size={15} aria-hidden="true" />
              </button>
            </div>
            <span className="vector-toolbar__meta">
              {formatArea(designSize.widthMm, designSize.heightMm)}
              {document ? ` · documento v${document.revision}` : " · sin vectorizar"}
            </span>
          </div>

          {viewMode === "overlay" && document && !outdated && (
            <div className="vector-toolbar__row">
              <label className="field__label" htmlFor="vector-overlay-opacity">
                Opacidad del raster
              </label>
              <input
                id="vector-overlay-opacity"
                type="range"
                className="slider vector-opacity__slider"
                min={0}
                max={100}
                step={5}
                value={Math.round(overlayOpacity * 100)}
                onChange={(event) =>
                  setOverlayOpacity(Number(event.target.value) / 100)
                }
              />
              <output className="vector-opacity__value">
                {Math.round(overlayOpacity * 100)}%
              </output>
            </div>
          )}

          {document ? (
            <VectorStage
              document={document}
              rasterUrl={rasterUrl}
              viewMode={viewMode}
              overlayOpacity={overlayOpacity}
              selectedComponentId={selectedComponentId}
              selectedNodeId={selectedNodeId}
              editMode={editMode}
              editable={editable}
              onSelectComponent={onSelectComponent}
              onSelectNode={onSelectNode}
              onCommitNodeMove={onCommitNodeMove}
              onCommitControlMove={onCommitControlMove}
            />
          ) : (
            <div className="vector-empty">
              <div className="empty-state">
                <p className="empty-state__title">Sin documento vectorial</p>
                <p className="empty-state__text">{stageHint}</p>
                {!isLoadingInput && inputInfo && !inputInfo.ready && (
                  <div className="empty-state__actions">
                    <Link
                      to="/nuevo-proyecto/procesamiento"
                      className="btn btn--secondary"
                    >
                      Volver a Procesamiento
                    </Link>
                  </div>
                )}
              </div>
            </div>
          )}

          <p className="vector-processing" role="status" aria-live="polite">
            {isVectorizing && (
              <>
                <LoaderCircle
                  size={15}
                  className="vector-processing__icon"
                  aria-hidden="true"
                />
                Vectorizando imagen…
              </>
            )}
          </p>
        </section>

        <aside className="vector-side">
          <section
            className="card vector-panel"
            aria-labelledby="vector-input-heading"
          >
            <header className="vector-panel__head">
              <h2 className="vector-panel__title" id="vector-input-heading">
                Entrada de vectorización
              </h2>
              <p className="field__hint">
                Se usa el resultado final en memoria de Procesamiento, a
                resolución completa y con su paleta real.
              </p>
            </header>
            <div className="vector-panel__body">
              <dl className="vector-facts">
                <div>
                  <dt>Raster procesado</dt>
                  <dd>
                    {inputInfo
                      ? inputInfo.rasterWidth > 0
                        ? formatDimensionsPx(
                            inputInfo.rasterWidth,
                            inputInfo.rasterHeight,
                          )
                        : "Sin procesar"
                      : "—"}
                  </dd>
                </div>
                <div>
                  <dt>Paleta controlada</dt>
                  <dd>
                    {inputInfo ? `${inputInfo.paletteColorCount} colores` : "—"}
                  </dd>
                </div>
                <div>
                  <dt>Transparencia</dt>
                  <dd>{inputInfo?.hasTransparency ? "Sí" : "No"}</dd>
                </div>
                <div>
                  <dt>Diseño físico</dt>
                  <dd>{formatArea(designSize.widthMm, designSize.heightMm)}</dd>
                </div>
                <div>
                  <dt>Bastidor</dt>
                  <dd>{hoopName}</dd>
                </div>
              </dl>

              <div className="field">
                <label className="field__label" htmlFor="vector-alpha-threshold">
                  Umbral de alfa (1–255)
                </label>
                <input
                  id="vector-alpha-threshold"
                  className="input"
                  type="number"
                  min={1}
                  max={255}
                  value={alphaThreshold}
                  disabled={isVectorizing}
                  onChange={(event) =>
                    onAlphaThresholdChange(Number(event.target.value))
                  }
                />
                <p className="field__hint">
                  Los píxeles semitransparentes con alfa inferior quedan fuera
                  de la vectorización; nunca se crean colores mezclados.
                </p>
                {inputInfo && inputInfo.partialAlphaPixels > 0 && (
                  <p className="field__warning">
                    Se detectaron {inputInfo.partialAlphaPixels} píxeles
                    semitransparentes en el resultado. Ajusta el umbral antes de
                    vectorizar para incluirlos o excluirlos.
                  </p>
                )}
              </div>

              {inputInfo && !inputInfo.ready && (
                <ul className="vector-warnings">
                  {inputInfo.blockers.map((blocker) => (
                    <li key={blocker}>{blocker}</li>
                  ))}
                </ul>
              )}
            </div>
          </section>

          {document && (
            <VectorPanel
              document={document}
              editable={editable}
              selectedComponentId={selectedComponentId}
              selectedNodeId={selectedNodeId}
              editMode={editMode}
              isBusy={isVectorizing}
              onToggleEditMode={onToggleEditMode}
              onSelectColorForComponent={onSelectColorForComponent}
              onDeleteComponent={onDeleteComponent}
              onSetNodeType={onSetNodeType}
            />
          )}
        </aside>
      </div>
    </div>
  );
}
