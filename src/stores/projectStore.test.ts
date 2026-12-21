import { beforeEach, describe, expect, it, vi } from "vitest";

import { findHoopPreset } from "../domain/hoops";
import { createDefaultSettings } from "../domain/imageSettings";
import type { ImageSourceInfo, ProcessResult } from "../types/image";

const { processImageMock, releaseImageMock } = vi.hoisted(() => ({
  processImageMock: vi.fn(),
  releaseImageMock: vi.fn(),
}));

vi.mock("../services/imageService", () => ({
  processImage: processImageMock,
  releaseImage: releaseImageMock,
  inspectImage: vi.fn(),
  sampleImageColor: vi.fn(),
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
});
