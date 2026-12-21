export type ImageFormat = "png" | "jpeg" | "webp";

export interface ImageSourceInfo {
  sourceId: string;
  fileName: string;
  width: number;
  height: number;
  format: ImageFormat;
  hasAlphaChannel: boolean;
  hasTransparentPixels: boolean;
  fileSizeBytes: number;
  previewWidth: number;
  previewHeight: number;
}

export interface RgbColor {
  r: number;
  g: number;
  b: number;
}

export interface RgbaColor extends RgbColor {
  a: number;
}

export interface PaletteColor extends RgbaColor {
  /** Píxeles visibles del resultado final que tienen exactamente este color. */
  pixelCount: number;
}

export interface BackgroundSettings {
  enabled: boolean;
  sampleColor: RgbColor | null;
  tolerance: number;
}

export interface ColorReductionSettings {
  enabled: boolean;
  maxColors: number;
  dithering: boolean;
}

export interface AdjustmentSettings {
  brightness: number;
  contrast: number;
  saturation: number;
  sharpness: number;
}

export type NoiseReductionLevel = "off" | "low" | "medium" | "high";

export interface ImageProcessingSettings {
  background: BackgroundSettings;
  colorReduction: ColorReductionSettings;
  adjustments: AdjustmentSettings;
  noiseReduction: NoiseReductionLevel;
}

export interface ProcessResult {
  sourceId: string;
  requestId: number;
  revision: number;
  applied: boolean;
  width: number;
  height: number;
  previewWidth: number;
  previewHeight: number;
  hasTransparency: boolean;
  palette: PaletteColor[];
  colorCount: number;
}

export interface SampledColor extends RgbColor {
  alpha: number;
  pixelX: number;
  pixelY: number;
}

/** Herramienta manual que escribe en la máscara de correcciones. */
export type EditStrokeTool = "erase" | "restore";

/** Resultado de una operación de edición sobre la máscara. */
export interface EditOutcome {
  changedPixels: number;
  canUndo: boolean;
  canRedo: boolean;
}
