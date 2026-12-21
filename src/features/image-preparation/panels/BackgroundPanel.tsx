import { Droplet, RotateCcw } from "lucide-react";

import SliderField from "../../../components/SliderField";
import { isBackgroundNeutral } from "../../../domain/imageSettings";
import type { BackgroundSettings } from "../../../types/image";
import { rgbToHex } from "../../../utils/format";

interface BackgroundPanelProps {
  background: BackgroundSettings;
  isSampling: boolean;
  canSample: boolean;
  onPatch: (patch: Partial<BackgroundSettings>) => void;
  onToggleSampling: () => void;
  onCancelSampling: () => void;
  onClearSample: () => void;
  onReset: () => void;
}

export default function BackgroundPanel({
  background,
  isSampling,
  canSample,
  onPatch,
  onToggleSampling,
  onCancelSampling,
  onClearSample,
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
            Mantén el fondo o elimina el color conectado a los bordes.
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

      <label className="check-row" htmlFor="background-enabled">
        <input
          id="background-enabled"
          type="checkbox"
          checked={background.enabled}
          onChange={(event) => onPatch({ enabled: event.target.checked })}
        />
        <span>Eliminar fondo</span>
      </label>
      <p className="field__hint">
        Solo se vuelven transparentes los píxeles conectados a los bordes que
        coinciden con la muestra; las zonas interiores se conservan.
      </p>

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
            {isSampling ? "Seleccionando en la imagen…" : "Elegir color en la imagen"}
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

      <SliderField
        id="background-tolerance"
        label="Tolerancia"
        value={background.tolerance}
        min={0}
        max={100}
        disabled={!background.enabled || !background.sampleColor}
        formatValue={(value) => `${value}%`}
        onChange={(value) => onPatch({ tolerance: value })}
        hint="Cuanto mayor es la tolerancia, más colores cercanos a la muestra se consideran fondo."
      />

      <p className="field__hint">
        No realiza segmentación semántica de fondos complejos (fotografías,
        cabello o degradados amplios).
      </p>
    </div>
  );
}
