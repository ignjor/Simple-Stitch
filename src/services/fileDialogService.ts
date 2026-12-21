import { open } from "@tauri-apps/plugin-dialog";

export const IMAGE_DIALOG_FILTER = {
  name: "Imágenes",
  extensions: ["png", "jpg", "jpeg", "webp"],
};

/**
 * Abre el selector nativo de archivos y devuelve la ruta elegida.
 *
 * Devuelve `null` cuando el usuario cancela; la cancelación es un resultado
 * normal del diálogo y no se trata como error.
 */
export async function pickImagePath(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    title: "Seleccionar imagen",
    filters: [IMAGE_DIALOG_FILTER],
  });

  return typeof selected === "string" ? selected : null;
}
