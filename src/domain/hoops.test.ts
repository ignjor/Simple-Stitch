import { describe, expect, it } from "vitest";

import {
  COMPATIBILITY_STATUS_LABELS,
  HOOP_PRESETS,
  findHoopPreset,
  sortHoopPresets,
  summarizeCompatibility,
} from "./hoops";

describe("catálogo de bastidores", () => {
  it("contiene solo las áreas documentadas de la fase 1", () => {
    const areas = HOOP_PRESETS.map((preset) => `${preset.widthMm}x${preset.heightMm}`);
    expect(areas).toEqual([
      "20x60",
      "30x50",
      "40x30",
      "100x100",
      "130x180",
      "160x260",
    ]);
    expect(areas).not.toContain("170x100");
    expect(areas).not.toContain("360x360");
  });

  it("marca la compatibilidad no documentada como no confirmada", () => {
    const small = findHoopPreset("hoop-20x60");
    expect(small).not.toBeNull();
    expect(small?.compatibleModels).toEqual(["PE460L"]);
    expect(
      small?.compatibility.find((entry) => entry.model === "BP1430L")?.status,
    ).toBe("unverified");

    const common = findHoopPreset("hoop-100x100");
    expect(common?.compatibleModels).toEqual(["PE460L", "BP1430L"]);

    const max = findHoopPreset("hoop-160x260");
    expect(max?.compatibleModels).toEqual(["BP1430L"]);
    expect(
      max?.compatibility.find((entry) => entry.model === "PE460L")?.status,
    ).toBe("incompatible");
  });

  it("no expone selección de máquina en el modelo del bastidor", () => {
    for (const preset of HOOP_PRESETS) {
      expect(Object.keys(preset)).not.toContain("machine");
      expect(Object.keys(preset)).not.toContain("selectedMachine");
    }
  });

  it("coloca los favoritos primero conservando el orden estable del catálogo", () => {
    const sorted = sortHoopPresets(HOOP_PRESETS, ["hoop-160x260", "hoop-30x50"]);
    expect(sorted.slice(0, 2).map((preset) => preset.id)).toEqual([
      "hoop-30x50",
      "hoop-160x260",
    ]);
    expect(sorted.slice(2).map((preset) => preset.id)).toEqual([
      "hoop-20x60",
      "hoop-40x30",
      "hoop-100x100",
      "hoop-130x180",
    ]);
  });

  it("resume la compatibilidad con etiquetas legibles", () => {
    const small = findHoopPreset("hoop-20x60");
    expect(small && summarizeCompatibility(small)).toBe(
      "PE460L: documentado · BP1430L: no confirmado",
    );
    expect(COMPATIBILITY_STATUS_LABELS.incompatible).toBe("No compatible");
  });
});
