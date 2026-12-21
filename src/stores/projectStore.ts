import { create } from "zustand";

import {
  createDefaultSettings,
  resetSettingsSection,
  type SettingsSection,
} from "../domain/imageSettings";
import type { HoopPreset } from "../domain/hoops";
import * as imageService from "../services/imageService";
import { toUiError, type UiError } from "../types/errors";
import type {
  AdjustmentSettings,
  BackgroundSettings,
  ColorReductionSettings,
  EditOutcome,
  EditStrokeTool,
  ImageProcessingSettings,
  ImageSourceInfo,
  NoiseReductionLevel,
  PaletteColor,
  RgbaColor,
} from "../types/image";
import {
  fitImageWithinArea,
  type DesignSize,
  type NormalizedPoint,
} from "../utils/geometry";

export interface PreviewSnapshot {
  revision: number;
  palette: PaletteColor[];
  colorCount: number;
  hasTransparency: boolean;
  previewWidth: number;
  previewHeight: number;
  lastAppliedRequestId: number;
}

interface ProjectState {
  source: ImageSourceInfo | null;
  selectedHoopId: string | null;
  designSize: DesignSize | null;
  settings: ImageProcessingSettings;
  preview: PreviewSnapshot | null;
  isImporting: boolean;
  importError: UiError | null;
  isProcessing: boolean;
  processingError: UiError | null;
  canUndo: boolean;
  canRedo: boolean;
  nextRequestId: number;
  activeRequestId: number;

  setImporting: (value: boolean) => void;
  setImportError: (error: UiError | null) => void;
  applyImportedImage: (source: ImageSourceInfo) => void;
  clearProject: () => void;
  selectHoop: (hoop: HoopPreset | null) => void;
  setDesignSize: (designSize: DesignSize) => void;
  setBackground: (patch: Partial<BackgroundSettings>) => void;
  setColorReduction: (patch: Partial<ColorReductionSettings>) => void;
  setAdjustments: (patch: Partial<AdjustmentSettings>) => void;
  setNoiseReduction: (level: NoiseReductionLevel) => void;
  resetSection: (section: SettingsSection) => void;
  runPreview: () => Promise<void>;
  applyRegionSelection: (point: NormalizedPoint) => Promise<EditOutcome | null>;
  applyEditStroke: (
    tool: EditStrokeTool,
    brushSize: number,
    points: NormalizedPoint[],
  ) => Promise<EditOutcome | null>;
  applyColorDeletionInSelection: (
    polygon: NormalizedPoint[],
    colors: RgbaColor[],
  ) => Promise<EditOutcome | null>;
  applyColorMergeInSelection: (
    polygon: NormalizedPoint[],
    source: RgbaColor,
    target: RgbaColor,
  ) => Promise<EditOutcome | null>;
  undoEdit: () => Promise<EditOutcome | null>;
  redoEdit: () => Promise<EditOutcome | null>;
}

/**
 * Estado del flujo de procesamiento (no persistido).
 *
 * Coordina la imagen importada, el bastidor, los ajustes y la vista previa.
 * La imagen codificada nunca se guarda aquí: solo la referencia `sourceId`
 * con la que Rust sirve las vistas previas y procesa bajo demanda.
 *
 * Las peticiones de vista previa llevan un `requestId` creciente. Una
 * respuesta que no corresponde a la petición activa se ignora, de modo que un
 * resultado lento y obsoleto nunca reemplaza una vista previa más reciente.
 *
 * Las ediciones de máscara (regiones, trazos, deshacer y rehacer) se encadenan
 * en una cola para aplicarse en el orden en que el usuario las realizó. Cada
 * edición confirmada actualiza el historial del backend y dispara una nueva
 * vista previa sin bloquear la interfaz.
 */
export const useProjectStore = create<ProjectState>()((set, get) => {
  let editQueue: Promise<void> = Promise.resolve();

  function scheduleEdit(
    task: (sourceId: string) => Promise<EditOutcome>,
    shouldPreview: (result: EditOutcome) => boolean = () => true,
  ): Promise<EditOutcome | null> {
    const sourceId = get().source?.sourceId;
    if (!sourceId) return Promise.resolve(null);

    const run = editQueue.then(async (): Promise<EditOutcome | null> => {
      if (get().source?.sourceId !== sourceId) return null;
      try {
        const result = await task(sourceId);
        if (get().source?.sourceId !== sourceId) return null;
        set({ canUndo: result.canUndo, canRedo: result.canRedo });
        if (shouldPreview(result)) {
          void get().runPreview();
        }
        return result;
      } catch (error) {
        if (get().source?.sourceId !== sourceId) return null;
        set({ processingError: toUiError(error) });
        return null;
      }
    });

    editQueue = run.then(
      () => undefined,
      () => undefined,
    );
    return run;
  }

  return {
  source: null,
  selectedHoopId: null,
  designSize: null,
  settings: createDefaultSettings(),
  preview: null,
  isImporting: false,
  importError: null,
  isProcessing: false,
  processingError: null,
  canUndo: false,
  canRedo: false,
  nextRequestId: 0,
  activeRequestId: 0,

  setImporting: (value) => set({ isImporting: value }),

  setImportError: (error) => set({ importError: error }),

  applyImportedImage: (source) => {
    const previousSource = get().source;
    if (previousSource) {
      void imageService.releaseImage(previousSource.sourceId);
    }
    set({
      source,
      selectedHoopId: null,
      designSize: null,
      settings: createDefaultSettings(),
      preview: null,
      importError: null,
      isProcessing: false,
      processingError: null,
      canUndo: false,
      canRedo: false,
      activeRequestId: 0,
    });
  },

  clearProject: () => {
    const previousSource = get().source;
    if (previousSource) {
      void imageService.releaseImage(previousSource.sourceId);
    }
    set({
      source: null,
      selectedHoopId: null,
      designSize: null,
      settings: createDefaultSettings(),
      preview: null,
      importError: null,
      isImporting: false,
      isProcessing: false,
      processingError: null,
      canUndo: false,
      canRedo: false,
      activeRequestId: 0,
    });
  },

  selectHoop: (hoop) => {
    const { source } = get();
    if (!hoop || !source) {
      set({ selectedHoopId: null, designSize: null });
      return;
    }
    set({
      selectedHoopId: hoop.id,
      designSize: fitImageWithinArea(
        source.width,
        source.height,
        hoop.widthMm,
        hoop.heightMm,
      ),
    });
  },

  setDesignSize: (designSize) => set({ designSize }),

  setBackground: (patch) =>
    set((state) => ({
      settings: {
        ...state.settings,
        background: { ...state.settings.background, ...patch },
      },
    })),

  setColorReduction: (patch) =>
    set((state) => ({
      settings: {
        ...state.settings,
        colorReduction: { ...state.settings.colorReduction, ...patch },
      },
    })),

  setAdjustments: (patch) =>
    set((state) => ({
      settings: {
        ...state.settings,
        adjustments: { ...state.settings.adjustments, ...patch },
      },
    })),

  setNoiseReduction: (level) =>
    set((state) => ({
      settings: { ...state.settings, noiseReduction: level },
    })),

  resetSection: (section) =>
    set((state) => ({ settings: resetSettingsSection(state.settings, section) })),

  runPreview: async () => {
    const { source, settings, nextRequestId } = get();
    if (!source) return;

    const requestId = nextRequestId + 1;
    set({
      nextRequestId: requestId,
      activeRequestId: requestId,
      isProcessing: true,
      processingError: null,
    });

    try {
      const result = await imageService.processImage(
        source.sourceId,
        settings,
        requestId,
      );
      const state = get();
      if (state.source?.sourceId !== source.sourceId) return;
      if (state.activeRequestId !== requestId) return;
      if (result.requestId !== requestId || !result.applied) {
        set({ isProcessing: false });
        return;
      }
      set({
        preview: {
          revision: result.revision,
          palette: result.palette,
          colorCount: result.colorCount,
          hasTransparency: result.hasTransparency,
          previewWidth: result.previewWidth,
          previewHeight: result.previewHeight,
          lastAppliedRequestId: requestId,
        },
        isProcessing: false,
        processingError: null,
      });
    } catch (error) {
      const state = get();
      if (state.source?.sourceId !== source.sourceId) return;
      if (state.activeRequestId !== requestId) return;
      set({ isProcessing: false, processingError: toUiError(error) });
    }
  },

  applyRegionSelection: (point) => {
    const settings = get().settings;
    return scheduleEdit(
      (sourceId) => imageService.selectRegion(sourceId, point.x, point.y, settings),
      (result) => result.changedPixels > 0,
    );
  },

  applyEditStroke: (tool, brushSize, points) =>
    scheduleEdit(
      (sourceId) =>
        imageService.applyEditStroke(sourceId, tool, brushSize, points),
      (result) => result.changedPixels > 0,
    ),

  applyColorDeletionInSelection: (polygon, colors) => {
    const settings = get().settings;
    return scheduleEdit(
      (sourceId) =>
        imageService.deleteColorsInSelection(sourceId, polygon, colors, settings),
      (result) => result.changedPixels > 0,
    );
  },

  applyColorMergeInSelection: (polygon, source, target) => {
    const settings = get().settings;
    return scheduleEdit(
      (sourceId) =>
        imageService.mergeColorsInSelection(
          sourceId,
          polygon,
          source,
          target,
          settings,
        ),
      (result) => result.changedPixels > 0,
    );
  },

  undoEdit: () => scheduleEdit((sourceId) => imageService.undoEdit(sourceId)),

  redoEdit: () => scheduleEdit((sourceId) => imageService.redoEdit(sourceId)),
  };
});
