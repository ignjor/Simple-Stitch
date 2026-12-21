export type PreviewVariant = "original" | "result";

/**
 * Origen del protocolo local `stitch://` registrado por Tauri.
 *
 * En Windows, Tauri sirve los esquemas personalizados como
 * `http://<esquema>.localhost`; en el resto de plataformas usa el esquema
 * directo. Solo se sirven vistas previas PNG en memoria del proceso Rust.
 */
const PREVIEW_ORIGIN =
  typeof navigator !== "undefined" && /windows/i.test(navigator.userAgent)
    ? "http://stitch.localhost"
    : "stitch://localhost";

export function buildPreviewUrl(
  sourceId: string,
  variant: PreviewVariant,
  revision = 0,
): string {
  return `${PREVIEW_ORIGIN}/preview/${encodeURIComponent(sourceId)}/${variant}?v=${revision}`;
}
