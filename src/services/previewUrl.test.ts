import { describe, expect, it } from "vitest";

import { buildPreviewUrl } from "./previewUrl";

describe("URLs de vista previa", () => {
  it("apunta al protocolo local en memoria con variante y revisión", () => {
    const url = buildPreviewUrl("img 1", "result", 3);
    expect(url).toContain("/preview/img%201/result?v=3");
    expect(url.startsWith("http://stitch.localhost") || url.startsWith("stitch://localhost")).toBe(
      true,
    );
  });

  it("distingue la vista previa original de la procesada", () => {
    expect(buildPreviewUrl("img-1", "original", 0)).toContain(
      "/preview/img-1/original?v=0",
    );
  });
});
