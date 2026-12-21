export interface UiError {
  code: string;
  message: string;
}

const FALLBACK_MESSAGE = "No se pudo completar la operación.";

/**
 * Normaliza cualquier error (respuesta estructurada de Tauri, Error o texto)
 * a un error comprensible para la interfaz.
 */
export function toUiError(error: unknown): UiError {
  if (error && typeof error === "object") {
    const candidate = error as { code?: unknown; message?: unknown };
    const message =
      typeof candidate.message === "string" && candidate.message.trim().length > 0
        ? candidate.message
        : FALLBACK_MESSAGE;
    const code =
      typeof candidate.code === "string" && candidate.code.length > 0
        ? candidate.code
        : "unknown_error";
    return { code, message };
  }
  if (typeof error === "string" && error.trim().length > 0) {
    return { code: "unknown_error", message: error };
  }
  return { code: "unknown_error", message: FALLBACK_MESSAGE };
}
