import { Droplet, LassoSelect, RotateCcw } from "lucide-react";

import SliderField from "../../../components/SliderField";
import { isBackgroundNeutral } from "../../../domain/imageSettings";
import type { BackgroundSettings } from "../../../types/image";
import { rgbToHex } from "../../../utils/format";

interface BackgroundPanelProps {
  background: BackgroundSettings;
  isSampling: boolean;
  canSample: boolean;
  isRegionToolActive: boolean;
  onPatch: (patch: Partial<BackgroundSettings>) => void;
  onToggleSampling: () => void;
  onCancelSampling: () => void;
  onClearSample: () => void;
  onToggleRegionTool: () => void;
  onReset: () => void;
}

export default function BackgroundPanel({
  background,
  isSampling,
  canSample,
  isRegionToolActive,
  onPatch,
  onToggleSampling,
  onCancelSampling,
  onClearSample,
  onToggleRegionTool,
  onReset,
}: BackgroundPanelProps) {
  const sampleHex = background.sampleColor
    ? rgbToHex(background.sampleColor)
    : null;

  return (
    <div className="panel-section">
      <div className="panel-section__head">
        <div>
          <h3 className="panel-section__title">Fondo</h3>
          <p className="panel-section__text">
            Gestiona el fondo exterior y las regiones interiores por separado.
          </p>
        </div>
        <button
          type="button"
          className="btn btn--ghost btn--sm"
          onClick={onReset}
          disabled={isBackgroundNeutral(background)}
        >
          <RotateCcw size={13} aria-hidden="true" />
          Restablecer
        </button>
      </div>

      <div className="panel-group">
        <h4 className="panel-group__title">Fondo exterior</h4>
        <p className="field__hint">
          Elimina el color conectado a los bordes. Los huecos interiores no se
          tocan automáticamente.
        </p>
        <label className="check-row" htmlFor="background-enabled">
          <input
            id="background-enabled"
            type="checkbox"
            checked={background.enabled}
            onChange={(event) => onPatch({ enabled: event.target.checked })}
          />
          <span>Eliminar fondo exterior</span>
        </label>

        <div className="field">
          <span className="field__label">Color de muestra</span>
          <div className="sample-field">
            <span
              className="sample-swatch"
              style={{ backgroundColor: sampleHex ?? "transparent" }}
              aria-hidden="true"
            />
            <span className="sample-field__value">
              {sampleHex ?? "Sin seleccionar"}
            </span>
            {background.sampleColor && (
              <button
                type="button"
                className="btn btn--ghost btn--sm"
                onClick={onClearSample}
              >
                Quitar
              </button>
            )}
          </div>
          <div className="sample-field__actions">
            <button
              type="button"
              className="btn btn--secondary btn--sm"
              onClick={onToggleSampling}
              disabled={!canSample || isSampling}
              aria-pressed={isSampling}
            >
              <Droplet size={14} aria-hidden="true" />
              {isSampling
                ? "Seleccionando en la imagen…"
                : "Elegir color en la imagen"}
            </button>
            {isSampling && (
              <button
                type="button"
                className="btn btn--ghost btn--sm"
                onClick={onCancelSampling}
              >
                Cancelar selección
              </button>
            )}
          </div>
          {isSampling && (
            <p className="field__hint">
              Haz clic sobre la imagen original del visor para tomar el color de
              fondo. Pulsa Esc para cancelar.
            </p>
          )}
        </div>

        {background.enabled && !background.sampleColor && (
          <p className="field__warning">
            Selecciona un color de muestra para aplicar la eliminación del fondo.
          </p>
        )}
      </div>

      <div className="panel-group">
        <h4 className="panel-group__title">Selección de regiones</h4>
        <p className="field__hint">
          Haz clic sobre cualquier zona cerrada, como el interior de una O, A, B
          o R, para volverla transparente. Cada selección se acumula sin
          recuperar las anteriores y los bordes antialias se respetan según la
          tolerancia.
        </p>
        <div className="sample-field__actions">
          <button
            type="button"
            className="btn btn--secondary btn--sm"
            onClick={onToggleRegionTool}
            aria-pressed={isRegionToolActive}
            disabled={isSampling}
          >
            <LassoSelect size={14} aria-hidden="true" />
            {isRegionToolActive
              ? "Seleccionando regiones…"
              : "Seleccionar región en la imagen"}
          </button>
          {isRegionToolActive && (
            <button
              type="button"
              className="btn btn--ghost btn--sm"
              onClick={onToggleRegionTool}
            >
              Terminar selección
            </button>
          )}
        </div>
        {isRegionToolActive && (
          <p className="field__hint">
            La herramienta Región está activa en el visor. Pulsa Deshacer para
            revertir la última selección.
          </p>
        )}
      </div>

      <SliderField
        id="background-tolerance"
        label="Tolerancia"
        value={background.tolerance}
        min={0}
        max={100}
        formatValue={(value) => `${value}%`}
        onChange={(value) => onPatch({ tolerance: value })}
        hint="Se aplica al fondo exterior y a la selección de regiones: cuanto mayor es, más colores cercanos entran en la región."
      />

      <p className="field__hint">
        No realiza segmentación semántica de fondos complejos (fotografías,
        cabello o degradados amplios).
      </p>
    </div>
  );
}
