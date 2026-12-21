import { beforeEach, describe, expect, it, vi } from "vitest";

const { openMock } = vi.hoisted(() => ({ openMock: vi.fn() }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: openMock }));

import { IMAGE_DIALOG_FILTER, pickImagePath } from "./fileDialogService";

describe("selector nativo de imágenes", () => {
  beforeEach(() => {
    openMock.mockReset();
  });

  it("devuelve la ruta seleccionada con filtros de imagen", async () => {
    openMock.mockResolvedValue("C:\\imagenes\\logo.png");
    await expect(pickImagePath()).resolves.toBe("C:\\imagenes\\logo.png");
    expect(openMock).toHaveBeenCalledWith(
      expect.objectContaining({
        multiple: false,
        directory: false,
        filters: [IMAGE_DIALOG_FILTER],
      }),
    );
  });

  it("trata la cancelación como resultado normal sin error", async () => {
    openMock.mockResolvedValue(null);
    await expect(pickImagePath()).resolves.toBeNull();
  });

  it("solo admite PNG, JPG/JPEG y WebP", () => {
    expect(IMAGE_DIALOG_FILTER.extensions).toEqual(["png", "jpg", "jpeg", "webp"]);
  });
});
