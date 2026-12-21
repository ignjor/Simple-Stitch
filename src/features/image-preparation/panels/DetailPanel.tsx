import { RotateCcw } from "lucide-react";

import SliderField from "../../../components/SliderField";
import { SETTING_LIMITS } from "../../../domain/imageSettings";
import type { NoiseReductionLevel } from "../../../types/image";

interface DetailPanelProps {
  noiseReduction: NoiseReductionLevel;
  sharpness: number;
  isNeutral: boolean;
  onNoiseChange: (level: NoiseReductionLevel) => void;
  onSharpnessChange: (value: number) => void;
  onReset: () => void;
}

const NOISE_OPTIONS: Array<{ value: NoiseReductionLevel; label: string }> = [
  { value: "off", label: "Desactivado" },
  { value: "low", label: "Suave" },
  { value: "medium", label: "Medio" },
  { value: "high", label: "Fuerte" },
];

export default function DetailPanel({
  noiseReduction,
  sharpness,
  isNeutral,
  onNoiseChange,
  onSharpnessChange,
  onReset,
}: DetailPanelProps) {
  return (
    <div className="panel-section">
      <div className="panel-section__head">
        <div>
          <h3 className="panel-section__title">Detalle</h3>
          <p className="panel-section__text">
            Limpia ruido y mejora la definición de bordes rasterizados.
          </p>
        </div>
        <button
          type="button"
          className="btn btn--ghost btn--sm"
          onClick={onReset}
          disabled={isNeutral}
        >
          <RotateCcw size={13} aria-hidden="true" />
          Restablecer
        </button>
      </div>

      <div className="field">
        <label className="field__label" htmlFor="noise-level">
          Reducción de ruido
        </label>
        <select
          id="noise-level"
          className="select"
          value={noiseReduction}
          onChange={(event) =>
            onNoiseChange(event.target.value as NoiseReductionLevel)
          }
        >
          {NOISE_OPTIONS.map((option) => (
            <option key={option.value} value={option.value}>
              {option.label}
            </option>
          ))}
        </select>
        <p className="field__hint">
          Filtro de mediana 3×3 que preserva contornos. «Suave» y «Medio» solo
          sustituyen píxeles aislados; «Fuerte» aplica dos pasadas completas.
        </p>
      </div>

      <SliderField
        id="detail-sharpness"
        label="Definición de bordes"
        value={sharpness}
        min={SETTING_LIMITS.sharpness.min}
        max={SETTING_LIMITS.sharpness.max}
        formatValue={(value) => `${value}%`}
        onChange={onSharpnessChange}
        hint="Máscara de enfoque moderada; no vectoriza ni redibuja contornos."
      />
    </div>
  );
}
