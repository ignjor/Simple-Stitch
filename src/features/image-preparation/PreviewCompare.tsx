import { useRef, useState, type PointerEvent as ReactPointerEvent } from "react";

import { mapPointerToImageNormalized, type NormalizedPoint } from "../../utils/geometry";
import "./preparation.css";

export type PreviewViewMode = "compare" | "result" | "original";

interface PreviewCompareProps {
  originalUrl: string;
  resultUrl: string;
  imageAspectRatio: number;
  viewMode: PreviewViewMode;
  comparePercent: number;
  onComparePercentChange: (value: number) => void;
  isSampling?: boolean;
  onSample?: (point: NormalizedPoint) => void;
}

/**
 * Comparador sincronizado original/resultado con el mismo encuadre.
 *
 * Ambas imágenes se apilan en el mismo contenedor con `object-fit: contain` y
 * la misma caja; en modo comparación, la original se recorta por la izquierda
 * según el porcentaje del divisor. El rango inferior permite mover el divisor
 * con teclado. En modo muestreo, el clic sobre la imagen devuelve coordenadas
 * normalizadas 0..1 para tomar el color de la imagen original en Rust.
 */
export default function PreviewCompare({
  originalUrl,
  resultUrl,
  imageAspectRatio,
  viewMode,
  comparePercent,
  onComparePercentChange,
  isSampling = false,
  onSample,
}: PreviewCompareProps) {
  const stageRef = useRef<HTMLDivElement>(null);
  const [isDragging, setIsDragging] = useState(false);

  function updateFromClientX(clientX: number) {
    const stage = stageRef.current;
    if (!stage) return;
    const rect = stage.getBoundingClientRect();
    if (rect.width <= 0) return;
    const percent = ((clientX - rect.left) / rect.width) * 100;
    onComparePercentChange(Math.min(100, Math.max(0, Math.round(percent))));
  }

  function handlePointerDown(event: ReactPointerEvent<HTMLDivElement>) {
    const stage = stageRef.current;
    if (!stage) return;

    if (isSampling && onSample) {
      const rect = stage.getBoundingClientRect();
      const point = mapPointerToImageNormalized(
        event.clientX,
        event.clientY,
        { left: rect.left, top: rect.top, width: rect.width, height: rect.height },
        imageAspectRatio,
      );
      if (point) {
        onSample(point);
      }
      return;
    }

    if (viewMode !== "compare") return;
    stage.setPointerCapture(event.pointerId);
    setIsDragging(true);
    updateFromClientX(event.clientX);
  }

  function handlePointerMove(event: ReactPointerEvent<HTMLDivElement>) {
    if (!isDragging || viewMode !== "compare" || isSampling) return;
    updateFromClientX(event.clientX);
  }

  function handlePointerUp(event: ReactPointerEvent<HTMLDivElement>) {
    if (!isDragging) return;
    const stage = stageRef.current;
    if (stage?.hasPointerCapture(event.pointerId)) {
      stage.releasePointerCapture(event.pointerId);
    }
    setIsDragging(false);
  }

  const showOriginalClip = viewMode === "compare";
  const singleLabel =
    viewMode === "original" ? "Original" : viewMode === "result" ? "Resultado" : null;

  return (
    <div className="preview-compare-wrap">
      <div
        ref={stageRef}
        className={`preview-compare checkerboard${
          isSampling ? " is-sampling" : ""
        }${viewMode === "compare" && !isSampling ? " is-draggable" : ""}`}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerUp}
      >
        <img
          className="preview-compare__image"
          src={resultUrl}
          alt="Resultado procesado"
          draggable={false}
        />
        {showOriginalClip && (
          <img
            className="preview-compare__image preview-compare__image--original"
            src={originalUrl}
            alt="Imagen original"
            draggable={false}
            style={{ clipPath: `inset(0 ${100 - comparePercent}% 0 0)` }}
          />
        )}

        {viewMode === "compare" && (
          <>
            <span className="preview-compare__label preview-compare__label--left">
              Original
            </span>
            <span className="preview-compare__label preview-compare__label--right">
              Resultado
            </span>
            <div
              className="preview-compare__divider"
              style={{ left: `${comparePercent}%` }}
              aria-hidden="true"
            >
              <span className="preview-compare__handle" />
            </div>
          </>
        )}

        {singleLabel && (
          <span
            className={`preview-compare__label ${
              viewMode === "original"
                ? "preview-compare__label--left"
                : "preview-compare__label--right"
            }`}
          >
            {singleLabel}
          </span>
        )}

        {isSampling && (
          <div className="preview-compare__sampling-hint" role="status">
            Haz clic sobre la imagen para tomar el color de fondo
          </div>
        )}
      </div>

      {viewMode === "compare" && (
        <div className="preview-compare__control">
          <label className="field__label" htmlFor="compare-range">
            Posición del comparador
          </label>
          <input
            id="compare-range"
            className="slider"
            type="range"
            min={0}
            max={100}
            step={1}
            value={comparePercent}
            aria-valuetext={`${comparePercent}% de la vista muestra la imagen original`}
            onChange={(event) => onComparePercentChange(Number(event.target.value))}
          />
        </div>
      )}
    </div>
  );
}
