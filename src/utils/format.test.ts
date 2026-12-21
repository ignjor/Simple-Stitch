import { describe, expect, it } from "vitest";

import {
  formatAreaWithCentimeters,
  formatFileSize,
  formatMillimetersToCentimeters,
  rgbToHex,
} from "./format";

describe("formato de valores", () => {
  it("muestra el área en milímetros y su equivalencia en centímetros", () => {
    expect(formatMillimetersToCentimeters(100)).toBe("10,0 cm");
    expect(formatAreaWithCentimeters(100, 100)).toBe(
      "100 mm × 100 mm (10,0 cm × 10,0 cm)",
    );
    expect(formatAreaWithCentimeters(130, 180)).toBe(
      "130 mm × 180 mm (13,0 cm × 18,0 cm)",
    );
  });

  it("formatea tamaños de archivo legibles", () => {
    expect(formatFileSize(512)).toBe("512 B");
    expect(formatFileSize(2048)).toBe("2,0 KB");
    expect(formatFileSize(2 * 1024 * 1024)).toBe("2,00 MB");
  });

  it("convierte colores RGB a hexadecimal", () => {
    expect(rgbToHex({ r: 255, g: 0, b: 128 })).toBe("#ff0080");
    expect(rgbToHex({ r: 0, g: 0, b: 0 })).toBe("#000000");
  });
});
