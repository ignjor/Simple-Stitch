import { RotateCcw } from "lucide-react";

import SliderField from "../../../components/SliderField";
import { colorsEqual } from "../../../domain/colorSelection";
import { isColorReductionNeutral, SETTING_LIMITS } from "../../../domain/imageSettings";
import type {
  ColorReductionSettings,
  PaletteColor,
  RgbaColor,
} from "../../../types/image";
import { rgbToHex } from "../../../utils/format";

interface ColorPanelProps {
  colorReduction: ColorReductionSettings;
  palette: PaletteColor[];
  colorCount: number;
  isProcessing: boolean;
  selectedColor: PaletteColor | null;
  hasLassoSelection: boolean;
  canDeleteInSelection: boolean;
  onPatch: (patch: Partial<ColorReductionSettings>) => void;
  onSelectColor: (color: RgbaColor | null) => void;
  onDeleteColorInSelection: () => void;
  onReset: () => void;
}

function pixelCountLabel(count: number): string {
  return `${count} ${count === 1 ? "píxel" : "píxeles"}`;
}

export default function ColorPanel({
  colorReduction,
  palette,
  colorCount,
  isProcessing,
  selectedColor,
  hasLassoSelection,
  canDeleteInSelection,
  onPatch,
  onSelectColor,
  onDeleteColorInSelection,
  onReset,
}: ColorPanelProps) {
  const enabled = colorReduction.enabled;
  const selectedHex = selectedColor ? rgbToHex(selectedColor) : null;

  let deletionHint: string;
  if (!enabled) {
    deletionHint = "Activa la reducción de colores para obtener una paleta.";
  } else if (palette.length === 0) {
    deletionHint = isProcessing
      ? "Calculando paleta…"
      : "Sin paleta disponible todavía.";
  } else if (!hasLassoSelection) {
    deletionHint =
      "Dibuja un lazo con la herramienta Lazo para delimitar la zona.";
  } else if (!selectedColor) {
    deletionHint = "Selecciona un color de la paleta.";
  } else if (isProcessing) {
    deletionHint = "Procesando…";
  } else {
    deletionHint =
      "Solo se eliminarán los píxeles de ese color dentro del área seleccionada; el resto del diseño no cambia.";
  }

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
            <ul
              className="palette-swatches"
              aria-label={`Paleta de ${colorCount} colores`}
            >
              {palette.map((color, index) => {
                const hex = rgbToHex(color);
                const isSelected = selectedColor
                  ? colorsEqual(selectedColor, color)
                  : false;
                return (
                  <li className="palette-item" key={`${hex}-${index}`}>
                    <button
                      type="button"
                      className={`palette-swatch${isSelected ? " is-selected" : ""}`}
                      style={{ backgroundColor: hex }}
                      aria-pressed={isSelected}
                      aria-label={`Color ${hex}, ${pixelCountLabel(color.pixelCount)}`}
                      title={`${hex} · ${pixelCountLabel(color.pixelCount)}`}
                      onClick={() =>
                        onSelectColor(
                          isSelected
                            ? null
                            : { r: color.r, g: color.g, b: color.b, a: color.a },
                        )
                      }
                    >
                      <span className="visually-hidden">{hex}</span>
                    </button>
                    <span className="palette-item__count" aria-hidden="true">
                      {color.pixelCount}
                    </span>
                  </li>
                );
              })}
            </ul>
          </>
        )}
      </div>

      <div className="palette-delete">
        <span className="field__label">Eliminar color en el lazo</span>
        {selectedColor && selectedHex ? (
          <div className="sample-field">
            <span
              className="sample-swatch"
              style={{ backgroundColor: selectedHex }}
              aria-hidden="true"
            />
            <span className="sample-field__value">
              {selectedHex} · {pixelCountLabel(selectedColor.pixelCount)}
            </span>
          </div>
        ) : (
          <p className="field__hint">Ningún color seleccionado.</p>
        )}
        <button
          type="button"
          className="btn btn--secondary btn--sm"
          onClick={onDeleteColorInSelection}
          disabled={!canDeleteInSelection}
        >
          Eliminar color en selección
        </button>
        <p className="field__hint">{deletionHint}</p>
      </div>
    </div>
  );
}
