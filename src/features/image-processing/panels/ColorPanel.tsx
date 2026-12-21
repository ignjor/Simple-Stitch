import { ArrowLeftRight, RotateCcw, X } from "lucide-react";

import SliderField from "../../../components/SliderField";
import {
  colorsEqual,
  type ColorOperationMode,
} from "../../../domain/colorSelection";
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
  mode: ColorOperationMode;
  selectedColors: PaletteColor[];
  hasLassoSelection: boolean;
  canDeleteInSelection: boolean;
  canMergeInSelection: boolean;
  onPatch: (patch: Partial<ColorReductionSettings>) => void;
  onModeChange: (mode: ColorOperationMode) => void;
  onSelectColor: (color: RgbaColor) => void;
  onClearSelection: () => void;
  onSwapMergeColors: () => void;
  onDeleteColorsInSelection: () => void;
  onMergeColorsInSelection: () => void;
  onReset: () => void;
}

function pixelCountLabel(count: number): string {
  return `${count} ${count === 1 ? "píxel" : "píxeles"}`;
}

function SampleField({ color }: { color: PaletteColor }) {
  const hex = rgbToHex(color);
  return (
    <div className="sample-field">
      <span
        className="sample-swatch"
        style={{ backgroundColor: hex }}
        aria-hidden="true"
      />
      <span className="sample-field__value">
        {hex} · {pixelCountLabel(color.pixelCount)}
      </span>
    </div>
  );
}

export default function ColorPanel({
  colorReduction,
  palette,
  colorCount,
  isProcessing,
  mode,
  selectedColors,
  hasLassoSelection,
  canDeleteInSelection,
  canMergeInSelection,
  onPatch,
  onModeChange,
  onSelectColor,
  onClearSelection,
  onSwapMergeColors,
  onDeleteColorsInSelection,
  onMergeColorsInSelection,
  onReset,
}: ColorPanelProps) {
  const enabled = colorReduction.enabled;
  const selectedCount = selectedColors.length;
  const origin = mode === "merge" ? (selectedColors[0] ?? null) : null;
  const target = mode === "merge" ? (selectedColors[1] ?? null) : null;

  let baseHint: string | null = null;
  if (!enabled) {
    baseHint = "Activa la reducción de colores para obtener una paleta.";
  } else if (palette.length === 0) {
    baseHint = isProcessing
      ? "Calculando paleta…"
      : "Sin paleta disponible todavía.";
  } else if (!hasLassoSelection) {
    baseHint = "Dibuja un lazo con la herramienta Lazo para delimitar la zona.";
  }

  let operationHint: string;
  if (baseHint) {
    operationHint = baseHint;
  } else if (mode === "delete") {
    if (selectedCount === 0) {
      operationHint = "Selecciona uno o varios colores de la paleta.";
    } else if (isProcessing) {
      operationHint = "Procesando…";
    } else {
      operationHint =
        "Solo se eliminarán los píxeles de esos colores dentro del área seleccionada; el resto del diseño no cambia.";
    }
  } else if (selectedCount === 0) {
    operationHint =
      "Elige el color de origen (primer clic) y el de destino (segundo clic).";
  } else if (selectedCount === 1) {
    operationHint = "Elige el color de destino (segundo clic).";
  } else if (isProcessing) {
    operationHint = "Procesando…";
  } else {
    operationHint =
      "Los píxeles del color de origen dentro del área seleccionada pasarán a ser del color de destino; el resto no cambia.";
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
                const selectedIndex = selectedColors.findIndex((entry) =>
                  colorsEqual(entry, color),
                );
                const isSelected = selectedIndex >= 0;
                const role =
                  mode === "merge" && selectedIndex === 0
                    ? "Origen"
                    : mode === "merge" && selectedIndex === 1
                      ? "Destino"
                      : null;
                return (
                  <li className="palette-item" key={`${hex}-${index}`}>
                    <button
                      type="button"
                      className={`palette-swatch${isSelected ? " is-selected" : ""}`}
                      style={{ backgroundColor: hex }}
                      aria-pressed={isSelected}
                      aria-label={`Color ${hex}, ${pixelCountLabel(color.pixelCount)}${
                        role ? `, ${role.toLowerCase()}` : ""
                      }`}
                      title={`${hex} · ${pixelCountLabel(color.pixelCount)}`}
                      onClick={() =>
                        onSelectColor({
                          r: color.r,
                          g: color.g,
                          b: color.b,
                          a: color.a,
                        })
                      }
                    >
                      <span className="visually-hidden">{hex}</span>
                    </button>
                    <span className="palette-item__count" aria-hidden="true">
                      {color.pixelCount}
                    </span>
                    {role && <span className="palette-item__role">{role}</span>}
                  </li>
                );
              })}
            </ul>
          </>
        )}
      </div>

      <div className="palette-operation">
        <div className="palette-operation__head">
          <span className="field__label">Operación en el lazo</span>
          <div
            className="segmented segmented--compact"
            role="group"
            aria-label="Operación de color"
          >
            <button
              type="button"
              className={`segmented__button${
                mode === "delete" ? " is-active" : ""
              }`}
              aria-pressed={mode === "delete"}
              onClick={() => onModeChange("delete")}
            >
              Eliminar colores
            </button>
            <button
              type="button"
              className={`segmented__button${
                mode === "merge" ? " is-active" : ""
              }`}
              aria-pressed={mode === "merge"}
              onClick={() => onModeChange("merge")}
            >
              Unir colores
            </button>
          </div>
        </div>

        {mode === "delete" ? (
          <>
            <div className="palette-selection">
              <p
                className="palette-selection__count"
                role="status"
                aria-live="polite"
              >
                {selectedCount === 0
                  ? "Ningún color seleccionado."
                  : `${selectedCount} ${
                      selectedCount === 1
                        ? "color seleccionado"
                        : "colores seleccionados"
                    }`}
              </p>
              <button
                type="button"
                className="btn btn--ghost btn--sm"
                onClick={onClearSelection}
                disabled={selectedCount === 0}
                title="Quitar la selección de colores"
              >
                <X size={13} aria-hidden="true" />
                Limpiar selección
              </button>
            </div>
            <button
              type="button"
              className="btn btn--secondary btn--sm"
              onClick={onDeleteColorsInSelection}
              disabled={!canDeleteInSelection}
            >
              Eliminar colores en selección
            </button>
          </>
        ) : (
          <>
            <div className="merge-roles">
              <div className="merge-role">
                <span className="merge-role__label">Origen</span>
                {origin ? (
                  <SampleField color={origin} />
                ) : (
                  <p className="merge-role__hint">
                    Elige el primer color de la paleta.
                  </p>
                )}
              </div>
              <div className="merge-role">
                <span className="merge-role__label">Destino</span>
                {target ? (
                  <SampleField color={target} />
                ) : (
                  <p className="merge-role__hint">
                    Elige el segundo color de la paleta.
                  </p>
                )}
              </div>
            </div>
            <div className="palette-selection">
              <button
                type="button"
                className="btn btn--ghost btn--sm"
                onClick={onSwapMergeColors}
                disabled={selectedCount !== 2}
                title="Intercambiar origen y destino"
              >
                <ArrowLeftRight size={13} aria-hidden="true" />
                Intercambiar
              </button>
              <button
                type="button"
                className="btn btn--ghost btn--sm"
                onClick={onClearSelection}
                disabled={selectedCount === 0}
                title="Quitar la selección de colores"
              >
                <X size={13} aria-hidden="true" />
                Limpiar selección
              </button>
            </div>
            <button
              type="button"
              className="btn btn--secondary btn--sm"
              onClick={onMergeColorsInSelection}
              disabled={!canMergeInSelection}
            >
              Unir colores en selección
            </button>
          </>
        )}

        <p className="field__hint">{operationHint}</p>
      </div>
    </div>
  );
}
