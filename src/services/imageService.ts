import { invoke } from "@tauri-apps/api/core";

import { toUiError, type UiError } from "../types/errors";
import type {
  EditOutcome,
  EditStrokeTool,
  ImageProcessingSettings,
  ImageSourceInfo,
  ProcessResult,
  RgbaColor,
  SampledColor,
} from "../types/image";
import type { NormalizedPoint } from "../utils/geometry";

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
 * Ejecuta el pipeline de procesamiento en Rust sobre la copia derivada.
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

/**
 * Elimina la región conectada que contiene el punto indicado (coordenadas
 * normalizadas 0..1) sobre la imagen base visible: fondo exterior y máscara
 * actuales, con la tolerancia de los ajustes.
 */
export function selectRegion(
  sourceId: string,
  normalizedX: number,
  normalizedY: number,
  settings: ImageProcessingSettings,
): Promise<EditOutcome> {
  return invokeCommand<EditOutcome>("select_region", {
    sourceId,
    normalizedX,
    normalizedY,
    settings,
  });
}

/**
 * Envía un trazo agrupado de goma o restauración sobre la máscara editable.
 * El tamaño del pincel se expresa en píxeles de la imagen original.
 */
export function applyEditStroke(
  sourceId: string,
  tool: EditStrokeTool,
  brushSize: number,
  points: NormalizedPoint[],
): Promise<EditOutcome> {
  return invokeCommand<EditOutcome>("apply_edit_stroke", {
    sourceId,
    tool,
    brushSize,
    points,
  });
}

/**
 * Elimina uno o varios colores exactos de la paleta cuantizada únicamente
 * dentro del polígono del lazo. El polígono y todos los colores viajan una
 * sola vez en una única operación atómica de historial.
 */
export function deleteColorsInSelection(
  sourceId: string,
  polygon: NormalizedPoint[],
  colors: RgbaColor[],
  settings: ImageProcessingSettings,
): Promise<EditOutcome> {
  return invokeCommand<EditOutcome>("delete_colors_in_selection", {
    sourceId,
    polygon,
    colors: colors.map((color) => ({
      r: color.r,
      g: color.g,
      b: color.b,
      a: color.a,
    })),
    settings,
  });
}

/**
 * Une dos colores exactos dentro del polígono del lazo: los píxeles del color
 * de origen pasan al RGBA exacto del destino en una única operación.
 */
export function mergeColorsInSelection(
  sourceId: string,
  polygon: NormalizedPoint[],
  source: RgbaColor,
  target: RgbaColor,
  settings: ImageProcessingSettings,
): Promise<EditOutcome> {
  return invokeCommand<EditOutcome>("merge_colors_in_selection", {
    sourceId,
    polygon,
    source: { r: source.r, g: source.g, b: source.b, a: source.a },
    target: { r: target.r, g: target.g, b: target.b, a: target.a },
    settings,
  });
}

/** Deshace la última edición manual de la máscara. */
export function undoEdit(sourceId: string): Promise<EditOutcome> {
  return invokeCommand<EditOutcome>("undo_edit", { sourceId });
}

/** Rehace la siguiente edición manual descartada por un deshacer. */
export function redoEdit(sourceId: string): Promise<EditOutcome> {
  return invokeCommand<EditOutcome>("redo_edit", { sourceId });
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
