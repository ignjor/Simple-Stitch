import { invoke } from "@tauri-apps/api/core";

import { toUiError, type UiError } from "../types/errors";
import type {
  VectorEditOperation,
  VectorEditResult,
  VectorEnvelope,
  VectorInputInfo,
  VectorizeParams,
  VectorizeResult,
} from "../types/vector";

/** Error normalizado de los comandos de vectorización. */
export class VectorServiceError extends Error {
  readonly code: string;

  constructor(error: UiError) {
    super(error.message);
    this.name = "VectorServiceError";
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
    throw new VectorServiceError(toUiError(error));
  }
}

/** Consulta si el resultado procesado en memoria está listo para vectorizar. */
export function inspectVectorInput(sourceId: string): Promise<VectorInputInfo> {
  return invokeCommand<VectorInputInfo>("inspect_vector_input", { sourceId });
}

/**
 * Vectoriza el resultado final en memoria de Procesamiento.
 *
 * `requestId` debe ser creciente; el backend descarta respuestas anteriores a
 * la última petición aplicada.
 */
export function vectorizeImage(
  sourceId: string,
  params: VectorizeParams,
  requestId: number,
): Promise<VectorizeResult> {
  return invokeCommand<VectorizeResult>("vectorize_image", {
    sourceId,
    params,
    requestId,
  });
}

/** Obtiene el documento vectorial vigente y su estado de obsolescencia. */
export function getVectorDocument(sourceId: string): Promise<VectorEnvelope> {
  return invokeCommand<VectorEnvelope>("get_vector_document", { sourceId });
}

/** Aplica una operación vectorial validada en Rust. */
export function applyVectorEdit(
  sourceId: string,
  operation: VectorEditOperation,
): Promise<VectorEditResult> {
  return invokeCommand<VectorEditResult>("apply_vector_edit", {
    sourceId,
    operation,
  });
}

/** Deshace la última operación vectorial. */
export function undoVectorEdit(sourceId: string): Promise<VectorEditResult> {
  return invokeCommand<VectorEditResult>("undo_vector_edit", { sourceId });
}

/** Rehace la siguiente operación vectorial descartada. */
export function redoVectorEdit(sourceId: string): Promise<VectorEditResult> {
  return invokeCommand<VectorEditResult>("redo_vector_edit", { sourceId });
}

/** Libera el documento vectorial en memoria; es una limpieza best-effort. */
export async function releaseVectorDocument(sourceId: string): Promise<void> {
  try {
    await invoke("release_vector_document", { sourceId });
  } catch {
    // La liberación no debe interrumpir el flujo del usuario.
  }
}
