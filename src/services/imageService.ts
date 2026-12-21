import { invoke } from "@tauri-apps/api/core";

import { toUiError, type UiError } from "../types/errors";
import type {
  ImageProcessingSettings,
  ImageSourceInfo,
  ProcessResult,
  SampledColor,
} from "../types/image";

/** Error normalizado de los comandos de imagen. */
export class ImageServiceError extends Error {
  readonly code: string;

  constructor(error: UiError) {
    super(error.message);
    this.name = "ImageServiceError";
    this.code = error.code;
  }
}

async function invokeCommand<T>(
  command: string,
  args: Record<string, unknown>,
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw new ImageServiceError(toUiError(error));
  }
}

/** Valida y decodifica una imagen seleccionada en Rust. Devuelve sus metadatos. */
export function inspectImage(path: string): Promise<ImageSourceInfo> {
  return invokeCommand<ImageSourceInfo>("inspect_image", { path });
}

/**
 * Ejecuta el pipeline de preparación en Rust sobre la copia derivada.
 *
 * `requestId` debe ser creciente; el backend descarta resultados anteriores a
 * la última petición aplicada.
 */
export function processImage(
  sourceId: string,
  settings: ImageProcessingSettings,
  requestId: number,
): Promise<ProcessResult> {
  return invokeCommand<ProcessResult>("process_image", {
    sourceId,
    settings,
    requestId,
  });
}

/** Toma una muestra de color de la imagen original en coordenadas 0..1. */
export function sampleImageColor(
  sourceId: string,
  normalizedX: number,
  normalizedY: number,
): Promise<SampledColor> {
  return invokeCommand<SampledColor>("sample_image_color", {
    sourceId,
    normalizedX,
    normalizedY,
  });
}

/** Libera la memoria de una imagen importada; es una limpieza best-effort. */
export async function releaseImage(sourceId: string): Promise<void> {
  try {
    await invoke("release_image", { sourceId });
  } catch {
    // La liberación no debe interrumpir el flujo del usuario.
  }
}
