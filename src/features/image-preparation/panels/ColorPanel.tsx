import { RotateCcw } from "lucide-react";

import SliderField from "../../../components/SliderField";
import { isColorReductionNeutral, SETTING_LIMITS } from "../../../domain/imageSettings";
import type { ColorReductionSettings, PaletteColor } from "../../../types/image";
import { rgbToHex } from "../../../utils/format";

interface ColorPanelProps {
  colorReduction: ColorReductionSettings;
  palette: PaletteColor[];
  colorCount: number;
  isProcessing: boolean;
  onPatch: (patch: Partial<ColorReductionSettings>) => void;
  onReset: () => void;
}

export default function ColorPanel({
  colorReduction,
  palette,
  colorCount,
  isProcessing,
  onPatch,
  onReset,
}: ColorPanelProps) {
  const enabled = colorReduction.enabled;

  return (
    <div className="panel-section">
      <div className="panel-section__head">
        <div>
          <h3 className="panel-section__title">Color</h3>
          <p className="panel-section__text">
            Reduce la imagen a una paleta limitada conservando la transparencia.
          </p>
        </div>
        <button
          type="button"
          className="btn btn--ghost btn--sm"
          onClick={onReset}
          disabled={isColorReductionNeutral(colorReduction)}
        >
          <RotateCcw size={13} aria-hidden="true" />
          Restablecer
        </button>
      </div>

      <label className="check-row" htmlFor="color-enabled">
        <input
          id="color-enabled"
          type="checkbox"
          checked={enabled}
          onChange={(event) => onPatch({ enabled: event.target.checked })}
        />
        <span>Reducir colores</span>
      </label>
      <p className="field__hint">
        Se aplica al final del pipeline. Los píxeles transparentes no se
        confunden con colores de hilo.
      </p>

      <SliderField
        id="color-max"
        label="Cantidad máxima de colores"
        value={colorReduction.maxColors}
        min={SETTING_LIMITS.maxColors.min}
        max={SETTING_LIMITS.maxColors.max}
        disabled={!enabled}
        formatValue={(value) => `${value} colores`}
        onChange={(value) => onPatch({ maxColors: value })}
        hint="La paleta final puede usar menos colores si la imagen no los necesita."
      />

      <label className="check-row" htmlFor="color-dithering">
        <input
          id="color-dithering"
          type="checkbox"
          checked={colorReduction.dithering}
          disabled={!enabled}
          onChange={(event) => onPatch({ dithering: event.target.checked })}
        />
        <span>Dithering (avanzado)</span>
      </label>
      <p className="field__hint">
        Añade variación local para suavizar degradados; puede generar más
        regiones pequeñas. Desactivado por defecto.
      </p>

      <div className="palette-block">
        <span className="field__label">Paleta resultante</span>
        {!enabled && (
          <p className="field__hint">La reducción de colores está desactivada.</p>
        )}
        {enabled && palette.length === 0 && (
          <p className="field__hint">
            {isProcessing ? "Calculando paleta…" : "Sin paleta disponible todavía."}
          </p>
        )}
        {enabled && palette.length > 0 && (
          <>
            <p className="palette-block__count">
              {colorCount} {colorCount === 1 ? "color" : "colores"}
            </p>
            <ul className="palette-swatches" aria-label={`Paleta de ${colorCount} colores`}>
              {palette.map((color, index) => {
                const hex = rgbToHex(color);
                return (
                  <li
                    className="palette-swatch"
                    key={`${hex}-${index}`}
                    style={{ backgroundColor: hex }}
                    title={hex}
                  >
                    <span className="visually-hidden">{hex}</span>
                  </li>
                );
              })}
            </ul>
          </>
        )}
      </div>
    </div>
  );
}
