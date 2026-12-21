import { beforeEach, describe, expect, it, vi } from "vitest";

import { findHoopPreset } from "../domain/hoops";
import { createDefaultSettings } from "../domain/imageSettings";
import type { ImageSourceInfo, ProcessResult } from "../types/image";

const {
  processImageMock,
  releaseImageMock,
  selectRegionMock,
  applyEditStrokeMock,
  deleteColorsInSelectionMock,
  mergeColorsInSelectionMock,
  undoEditMock,
  redoEditMock,
} = vi.hoisted(() => ({
  processImageMock: vi.fn(),
  releaseImageMock: vi.fn(),
  selectRegionMock: vi.fn(),
  applyEditStrokeMock: vi.fn(),
  deleteColorsInSelectionMock: vi.fn(),
  mergeColorsInSelectionMock: vi.fn(),
  undoEditMock: vi.fn(),
  redoEditMock: vi.fn(),
}));

vi.mock("../services/imageService", () => ({
  processImage: processImageMock,
  releaseImage: releaseImageMock,
  inspectImage: vi.fn(),
  sampleImageColor: vi.fn(),
  selectRegion: selectRegionMock,
  applyEditStroke: applyEditStrokeMock,
  deleteColorsInSelection: deleteColorsInSelectionMock,
  mergeColorsInSelection: mergeColorsInSelectionMock,
  undoEdit: undoEditMock,
  redoEdit: redoEditMock,
}));

import { useProjectStore } from "./projectStore";

const source: ImageSourceInfo = {
  sourceId: "img-1",
  fileName: "logo.png",
  width: 400,
  height: 200,
  format: "png",
  hasAlphaChannel: true,
  hasTransparentPixels: false,
  fileSizeBytes: 2048,
  previewWidth: 400,
  previewHeight: 200,
};

function processResult(
  requestId: number,
  revision: number,
  overrides: Partial<ProcessResult> = {},
): ProcessResult {
  return {
    sourceId: "img-1",
    requestId,
    revision,
    applied: true,
    width: 400,
    height: 200,
    previewWidth: 400,
    previewHeight: 200,
    hasTransparency: false,
    palette: [],
    colorCount: 0,
    ...overrides,
  };
}

describe("estado del proyecto", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    releaseImageMock.mockResolvedValue(undefined);
    useProjectStore.setState({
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
    });
  });

  it("selecciona bastidor y ajusta la imagen con proporción conservada", () => {
    useProjectStore.getState().applyImportedImage(source);
    const hoop = findHoopPreset("hoop-100x100");
    expect(hoop).not.toBeNull();
    if (!hoop) return;

    useProjectStore.getState().selectHoop(hoop);
    expect(useProjectStore.getState().selectedHoopId).toBe(hoop.id);
    expect(useProjectStore.getState().designSize).toEqual({
      widthMm: 100,
      heightMm: 50,
    });
  });

  it("al importar una imagen nueva reinicia bastidor y ajustes y libera la anterior", () => {
    useProjectStore.getState().applyImportedImage(source);
    const hoop = findHoopPreset("hoop-130x180");
    if (hoop) useProjectStore.getState().selectHoop(hoop);
    useProjectStore.getState().setAdjustments({ brightness: 40 });

    const nextSource = { ...source, sourceId: "img-2", fileName: "nuevo.jpg" };
    useProjectStore.getState().applyImportedImage(nextSource);

    expect(releaseImageMock).toHaveBeenCalledWith("img-1");
    expect(useProjectStore.getState().source?.sourceId).toBe("img-2");
    expect(useProjectStore.getState().selectedHoopId).toBeNull();
    expect(useProjectStore.getState().designSize).toBeNull();
    expect(useProjectStore.getState().settings).toEqual(createDefaultSettings());
  });

  it("un cambio de ajustes solicita una vista previa a Rust", async () => {
    processImageMock.mockResolvedValue(processResult(1, 1));
    useProjectStore.getState().applyImportedImage(source);
    useProjectStore
      .getState()
      .setBackground({ enabled: true, sampleColor: { r: 255, g: 255, b: 255 } });

    await useProjectStore.getState().runPreview();

    expect(processImageMock).toHaveBeenCalledTimes(1);
    const [sourceId, settings, requestId] = processImageMock.mock.calls[0];
    expect(sourceId).toBe("img-1");
    expect(settings.background.enabled).toBe(true);
    expect(requestId).toBe(1);
    expect(useProjectStore.getState().preview?.revision).toBe(1);
    expect(useProjectStore.getState().isProcessing).toBe(false);
  });

  it("ignora respuestas obsoletas que llegan después de una más reciente", async () => {
    let resolveFirst!: (value: ProcessResult) => void;
    let resolveSecond!: (value: ProcessResult) => void;
    processImageMock
      .mockImplementationOnce(
        () => new Promise<ProcessResult>((resolve) => (resolveFirst = resolve)),
      )
      .mockImplementationOnce(
        () => new Promise<ProcessResult>((resolve) => (resolveSecond = resolve)),
      );

    useProjectStore.getState().applyImportedImage(source);
    useProjectStore.getState().setAdjustments({ brightness: 10 });
    const firstRequest = useProjectStore.getState().runPreview();
    useProjectStore.getState().setAdjustments({ brightness: 20 });
    const secondRequest = useProjectStore.getState().runPreview();

    resolveSecond(processResult(2, 2));
    await secondRequest;
    expect(useProjectStore.getState().preview?.revision).toBe(2);
    expect(useProjectStore.getState().preview?.lastAppliedRequestId).toBe(2);

    resolveFirst(processResult(1, 1));
    await firstRequest;
    expect(useProjectStore.getState().preview?.revision).toBe(2);
  });

  it("expone errores de procesamiento comprensibles sin dejar de procesar", async () => {
    processImageMock.mockRejectedValue(new Error("No se pudo procesar la imagen."));
    useProjectStore.getState().applyImportedImage(source);
    await useProjectStore.getState().runPreview();
    expect(useProjectStore.getState().processingError?.message).toBe(
      "No se pudo procesar la imagen.",
    );
    expect(useProjectStore.getState().isProcessing).toBe(false);
  });

  it("restablecer todos los ajustes devuelve el estado neutro", () => {
    useProjectStore.getState().setNoiseReduction("high");
    useProjectStore.getState().setAdjustments({ sharpness: 60, contrast: 20 });
    useProjectStore.getState().resetSection("all");
    expect(useProjectStore.getState().settings).toEqual(createDefaultSettings());
  });

  it("selecciona una región con la tolerancia activa y actualiza el historial", async () => {
    processImageMock.mockResolvedValue(processResult(1, 1));
    selectRegionMock.mockResolvedValue({
      changedPixels: 12,
      canUndo: true,
      canRedo: false,
    });
    useProjectStore.getState().applyImportedImage(source);
    useProjectStore.getState().setBackground({ tolerance: 25 });
    const settings = useProjectStore.getState().settings;

    const outcome = await useProjectStore
      .getState()
      .applyRegionSelection({ x: 0.25, y: 0.75 });

    expect(selectRegionMock).toHaveBeenCalledWith("img-1", 0.25, 0.75, settings);
    expect(selectRegionMock.mock.calls[0][3].background.tolerance).toBe(25);
    expect(outcome).toEqual({ changedPixels: 12, canUndo: true, canRedo: false });
    expect(useProjectStore.getState().canUndo).toBe(true);
    expect(useProjectStore.getState().canRedo).toBe(false);
    expect(processImageMock).toHaveBeenCalledTimes(1);
  });

  it("envía los trazos agrupados con herramienta y tamaño de pincel", async () => {
    processImageMock.mockResolvedValue(processResult(1, 1));
    applyEditStrokeMock.mockResolvedValue({
      changedPixels: 40,
      canUndo: true,
      canRedo: false,
    });
    useProjectStore.getState().applyImportedImage(source);
    const points = [
      { x: 0.1, y: 0.2 },
      { x: 0.2, y: 0.3 },
    ];

    await useProjectStore.getState().applyEditStroke("erase", 30, points);

    expect(applyEditStrokeMock).toHaveBeenCalledWith("img-1", "erase", 30, points);
    expect(useProjectStore.getState().canUndo).toBe(true);
    expect(processImageMock).toHaveBeenCalledTimes(1);
  });

  it("deshacer y rehacer actualizan los estados habilitados", async () => {
    processImageMock.mockResolvedValue(processResult(1, 1));
    undoEditMock.mockResolvedValue({
      changedPixels: 10,
      canUndo: false,
      canRedo: true,
    });
    redoEditMock.mockResolvedValue({
      changedPixels: 10,
      canUndo: true,
      canRedo: false,
    });
    useProjectStore.getState().applyImportedImage(source);

    await useProjectStore.getState().undoEdit();
    expect(useProjectStore.getState().canUndo).toBe(false);
    expect(useProjectStore.getState().canRedo).toBe(true);

    await useProjectStore.getState().redoEdit();
    expect(useProjectStore.getState().canUndo).toBe(true);
    expect(useProjectStore.getState().canRedo).toBe(false);
  });

  it("al importar una imagen nueva se limpia el historial de ediciones", () => {
    useProjectStore.getState().applyImportedImage(source);
    useProjectStore.setState({ canUndo: true, canRedo: true });

    useProjectStore
      .getState()
      .applyImportedImage({ ...source, sourceId: "img-3", fileName: "otra.png" });

    expect(useProjectStore.getState().canUndo).toBe(false);
    expect(useProjectStore.getState().canRedo).toBe(false);
  });

  it("expone el error de una edición sin dejar el historial inconsistente", async () => {
    selectRegionMock.mockRejectedValue(new Error("No se pudo seleccionar la región."));
    useProjectStore.getState().applyImportedImage(source);

    const outcome = await useProjectStore
      .getState()
      .applyRegionSelection({ x: 0.5, y: 0.5 });

    expect(outcome).toBeNull();
    expect(useProjectStore.getState().processingError?.message).toBe(
      "No se pudo seleccionar la región.",
    );
    expect(useProjectStore.getState().canUndo).toBe(false);
    expect(processImageMock).not.toHaveBeenCalled();
  });

  it("elimina varios colores en el lazo en una sola llamada atómica y relanza una preview", async () => {
    processImageMock.mockResolvedValue(
      processResult(1, 1, {
        palette: [
          { r: 200, g: 40, b: 40, a: 255, pixelCount: 4 },
          { r: 150, g: 150, b: 150, a: 255, pixelCount: 2 },
        ],
        colorCount: 2,
      }),
    );
    deleteColorsInSelectionMock.mockResolvedValue({
      changedPixels: 18,
      canUndo: true,
      canRedo: false,
    });
    useProjectStore.getState().applyImportedImage(source);
    const settings = useProjectStore.getState().settings;
    const polygon = [
      { x: 0.1, y: 0.1 },
      { x: 0.9, y: 0.1 },
      { x: 0.9, y: 0.5 },
    ];
    const colors = [
      { r: 150, g: 150, b: 150, a: 255 },
      { r: 20, g: 20, b: 20, a: 255 },
    ];

    const outcome = await useProjectStore
      .getState()
      .applyColorDeletionInSelection(polygon, colors);

    expect(deleteColorsInSelectionMock).toHaveBeenCalledTimes(1);
    expect(deleteColorsInSelectionMock).toHaveBeenCalledWith(
      "img-1",
      polygon,
      colors,
      settings,
    );
    expect(outcome).toEqual({ changedPixels: 18, canUndo: true, canRedo: false });
    expect(useProjectStore.getState().canUndo).toBe(true);
    expect(processImageMock).toHaveBeenCalledTimes(1);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(useProjectStore.getState().preview?.palette).toEqual([
      { r: 200, g: 40, b: 40, a: 255, pixelCount: 4 },
      { r: 150, g: 150, b: 150, a: 255, pixelCount: 2 },
    ]);
    expect(useProjectStore.getState().preview?.colorCount).toBe(2);
  });

  it("une dos colores en el lazo enviando origen, destino y ajustes una sola vez", async () => {
    processImageMock.mockResolvedValue(
      processResult(1, 1, {
        palette: [{ r: 16, g: 128, b: 89, a: 255, pixelCount: 30 }],
        colorCount: 1,
      }),
    );
    mergeColorsInSelectionMock.mockResolvedValue({
      changedPixels: 24,
      canUndo: true,
      canRedo: false,
    });
    useProjectStore.getState().applyImportedImage(source);
    const settings = useProjectStore.getState().settings;
    const polygon = [
      { x: 0.1, y: 0.1 },
      { x: 0.9, y: 0.1 },
      { x: 0.9, y: 0.5 },
    ];
    const origin = { r: 8, g: 4, b: 96, a: 255 };
    const target = { r: 16, g: 128, b: 89, a: 255 };

    const outcome = await useProjectStore
      .getState()
      .applyColorMergeInSelection(polygon, origin, target);

    expect(mergeColorsInSelectionMock).toHaveBeenCalledTimes(1);
    expect(mergeColorsInSelectionMock).toHaveBeenCalledWith(
      "img-1",
      polygon,
      origin,
      target,
      settings,
    );
    expect(deleteColorsInSelectionMock).not.toHaveBeenCalled();
    expect(outcome).toEqual({ changedPixels: 24, canUndo: true, canRedo: false });
    expect(useProjectStore.getState().canUndo).toBe(true);
    expect(processImageMock).toHaveBeenCalledTimes(1);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(useProjectStore.getState().preview?.palette).toEqual([
      { r: 16, g: 128, b: 89, a: 255, pixelCount: 30 },
    ]);
  });

  it("no solicita nueva vista previa cuando no hay píxeles coincidentes", async () => {
    deleteColorsInSelectionMock.mockResolvedValue({
      changedPixels: 0,
      canUndo: false,
      canRedo: false,
    });
    mergeColorsInSelectionMock.mockResolvedValue({
      changedPixels: 0,
      canUndo: false,
      canRedo: false,
    });
    useProjectStore.getState().applyImportedImage(source);
    const polygon = [
      { x: 0, y: 0 },
      { x: 1, y: 0 },
      { x: 1, y: 1 },
    ];

    const deletion = await useProjectStore
      .getState()
      .applyColorDeletionInSelection(polygon, [{ r: 1, g: 2, b: 3, a: 255 }]);
    const merge = await useProjectStore
      .getState()
      .applyColorMergeInSelection(
        polygon,
        { r: 1, g: 2, b: 3, a: 255 },
        { r: 4, g: 5, b: 6, a: 255 },
      );

    expect(deletion?.changedPixels).toBe(0);
    expect(merge?.changedPixels).toBe(0);
    expect(processImageMock).not.toHaveBeenCalled();
    expect(useProjectStore.getState().canUndo).toBe(false);
  });

  it("propaga errores de las operaciones de color sin dejar historial", async () => {
    deleteColorsInSelectionMock.mockRejectedValue(
      new Error("La reducción de colores debe estar activa."),
    );
    mergeColorsInSelectionMock.mockRejectedValue(
      new Error("El color de origen y el de destino deben ser distintos."),
    );
    useProjectStore.getState().applyImportedImage(source);
    const polygon = [
      { x: 0, y: 0 },
      { x: 1, y: 0 },
      { x: 1, y: 1 },
    ];

    const deletion = await useProjectStore
      .getState()
      .applyColorDeletionInSelection(polygon, [{ r: 1, g: 2, b: 3, a: 255 }]);
    expect(deletion).toBeNull();
    expect(useProjectStore.getState().processingError?.message).toBe(
      "La reducción de colores debe estar activa.",
    );
    expect(useProjectStore.getState().canUndo).toBe(false);

    const merge = await useProjectStore
      .getState()
      .applyColorMergeInSelection(
        polygon,
        { r: 1, g: 2, b: 3, a: 255 },
        { r: 1, g: 2, b: 3, a: 255 },
      );
    expect(merge).toBeNull();
    expect(useProjectStore.getState().processingError?.message).toBe(
      "El color de origen y el de destino deben ser distintos.",
    );
    expect(useProjectStore.getState().canUndo).toBe(false);
    expect(processImageMock).not.toHaveBeenCalled();
  });

  it("mantiene el indicador activo hasta que termina la solicitud vigente", async () => {
    let resolveFirst!: (value: ProcessResult) => void;
    let resolveSecond!: (value: ProcessResult) => void;
    processImageMock
      .mockImplementationOnce(
        () => new Promise<ProcessResult>((resolve) => (resolveFirst = resolve)),
      )
      .mockImplementationOnce(
        () => new Promise<ProcessResult>((resolve) => (resolveSecond = resolve)),
      );

    useProjectStore.getState().applyImportedImage(source);
    const firstRequest = useProjectStore.getState().runPreview();
    expect(useProjectStore.getState().isProcessing).toBe(true);
    const secondRequest = useProjectStore.getState().runPreview();
    expect(useProjectStore.getState().isProcessing).toBe(true);

    // Una respuesta obsoleta no oculta el indicador de la solicitud reciente.
    resolveFirst(processResult(1, 1));
    await firstRequest;
    expect(useProjectStore.getState().isProcessing).toBe(true);
    expect(useProjectStore.getState().preview).toBeNull();

    resolveSecond(processResult(2, 2));
    await secondRequest;
    expect(useProjectStore.getState().isProcessing).toBe(false);
    expect(useProjectStore.getState().preview?.revision).toBe(2);
  });

  it("oculta el indicador cuando la solicitud vigente falla sin afectar a una más reciente", async () => {
    let rejectFirst!: (error: Error) => void;
    let resolveSecond!: (value: ProcessResult) => void;
    processImageMock
      .mockImplementationOnce(
        () => new Promise<ProcessResult>((_, reject) => (rejectFirst = reject)),
      )
      .mockImplementationOnce(
        () => new Promise<ProcessResult>((resolve) => (resolveSecond = resolve)),
      );

    useProjectStore.getState().applyImportedImage(source);
    const firstRequest = useProjectStore.getState().runPreview();
    const secondRequest = useProjectStore.getState().runPreview();

    rejectFirst(new Error("Fallo obsoleto"));
    await firstRequest;
    expect(useProjectStore.getState().isProcessing).toBe(true);
    expect(useProjectStore.getState().processingError).toBeNull();

    resolveSecond(processResult(2, 2));
    await secondRequest;
    expect(useProjectStore.getState().isProcessing).toBe(false);
    expect(useProjectStore.getState().processingError).toBeNull();
  });
});
