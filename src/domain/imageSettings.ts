import type {
  AdjustmentSettings,
  BackgroundSettings,
  ColorReductionSettings,
  ImageProcessingSettings,
} from "../types/image";

/** Rangos de UI aceptados por el motor Rust. */
export const SETTING_LIMITS = {
  brightness: { min: -100, max: 100 },
  contrast: { min: -100, max: 100 },
  saturation: { min: -100, max: 100 },
  sharpness: { min: 0, max: 100 },
  tolerance: { min: 0, max: 100 },
  maxColors: { min: 2, max: 64 },
} as const;

export type SettingsSection = "background" | "color" | "tone" | "detail" | "all";

const DEFAULT_BACKGROUND: BackgroundSettings = {
  enabled: false,
  sampleColor: null,
  tolerance: 12,
};

const DEFAULT_COLOR_REDUCTION: ColorReductionSettings = {
  enabled: false,
  maxColors: 16,
  dithering: false,
};

const DEFAULT_ADJUSTMENTS: AdjustmentSettings = {
  brightness: 0,
  contrast: 0,
  saturation: 0,
  sharpness: 0,
};

/** Crea ajustes neutros nuevos (sin compartir referencias mutables). */
export function createDefaultSettings(): ImageProcessingSettings {
  return {
    background: { ...DEFAULT_BACKGROUND },
    colorReduction: { ...DEFAULT_COLOR_REDUCTION },
    adjustments: { ...DEFAULT_ADJUSTMENTS },
    noiseReduction: "off",
  };
}

export function isBackgroundNeutral(background: BackgroundSettings): boolean {
  return (
    !background.enabled &&
    background.sampleColor === null &&
    background.tolerance === DEFAULT_BACKGROUND.tolerance
  );
}

export function isColorReductionNeutral(colorReduction: ColorReductionSettings): boolean {
  return (
    !colorReduction.enabled &&
    colorReduction.maxColors === DEFAULT_COLOR_REDUCTION.maxColors &&
    !colorReduction.dithering
  );
}

export function areTonalAdjustmentsNeutral(adjustments: AdjustmentSettings): boolean {
  return (
    adjustments.brightness === 0 &&
    adjustments.contrast === 0 &&
    adjustments.saturation === 0
  );
}

export function isDetailNeutral(settings: ImageProcessingSettings): boolean {
  return settings.noiseReduction === "off" && settings.adjustments.sharpness === 0;
}

export function isDefaultSettings(settings: ImageProcessingSettings): boolean {
  return (
    isBackgroundNeutral(settings.background) &&
    isColorReductionNeutral(settings.colorReduction) &&
    areTonalAdjustmentsNeutral(settings.adjustments) &&
    isDetailNeutral(settings)
  );
}

export function resetSettingsSection(
  settings: ImageProcessingSettings,
  section: SettingsSection,
): ImageProcessingSettings {
  switch (section) {
    case "background":
      return { ...settings, background: { ...DEFAULT_BACKGROUND } };
    case "color":
      return { ...settings, colorReduction: { ...DEFAULT_COLOR_REDUCTION } };
    case "tone":
      return {
        ...settings,
        adjustments: {
          ...settings.adjustments,
          brightness: 0,
          contrast: 0,
          saturation: 0,
        },
      };
    case "detail":
      return {
        ...settings,
        noiseReduction: "off",
        adjustments: { ...settings.adjustments, sharpness: 0 },
      };
    case "all":
    default:
      return createDefaultSettings();
  }
}
