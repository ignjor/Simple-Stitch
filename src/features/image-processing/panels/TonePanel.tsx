import { RotateCcw } from "lucide-react";

import SliderField from "../../../components/SliderField";
import { areTonalAdjustmentsNeutral, SETTING_LIMITS } from "../../../domain/imageSettings";
import type { AdjustmentSettings } from "../../../types/image";
import { formatSignedValue } from "../../../utils/format";

interface TonePanelProps {
  adjustments: AdjustmentSettings;
  onPatch: (patch: Partial<AdjustmentSettings>) => void;
  onReset: () => void;
}

export default function TonePanel({ adjustments, onPatch, onReset }: TonePanelProps) {
  return (
    <div className="panel-section">
      <div className="panel-section__head">
        <div>
          <h3 className="panel-section__title">Tono</h3>
          <p className="panel-section__text">
            Ajusta luminosidad, separación tonal y saturación sin deformar la
            imagen.
          </p>
        </div>
        <button
          type="button"
          className="btn btn--ghost btn--sm"
          onClick={onReset}
          disabled={areTonalAdjustmentsNeutral(adjustments)}
        >
          <RotateCcw size={13} aria-hidden="true" />
          Restablecer
        </button>
      </div>

      <SliderField
        id="tone-brightness"
        label="Brillo"
        value={adjustments.brightness}
        min={SETTING_LIMITS.brightness.min}
        max={SETTING_LIMITS.brightness.max}
        formatValue={formatSignedValue}
        onChange={(value) => onPatch({ brightness: value })}
      />

      <SliderField
        id="tone-contrast"
        label="Contraste"
        value={adjustments.contrast}
        min={SETTING_LIMITS.contrast.min}
        max={SETTING_LIMITS.contrast.max}
        formatValue={formatSignedValue}
        onChange={(value) => onPatch({ contrast: value })}
      />

      <SliderField
        id="tone-saturation"
        label="Saturación"
        value={adjustments.saturation}
        min={SETTING_LIMITS.saturation.min}
        max={SETTING_LIMITS.saturation.max}
        formatValue={formatSignedValue}
        onChange={(value) => onPatch({ saturation: value })}
      />
    </div>
  );
}
