import { describe, expect, it } from "vitest";

import {
  createDefaultSettings,
  isDefaultSettings,
  resetSettingsSection,
} from "./imageSettings";

describe("ajustes de imagen", () => {
  it("parte de ajustes neutros y desactivados", () => {
    const settings = createDefaultSettings();
    expect(settings.background).toEqual({
      enabled: false,
      sampleColor: null,
      tolerance: 12,
    });
    expect(settings.colorReduction).toEqual({
      enabled: false,
      maxColors: 16,
      dithering: false,
    });
    expect(settings.adjustments).toEqual({
      brightness: 0,
      contrast: 0,
      saturation: 0,
      sharpness: 0,
    });
    expect(settings.noiseReduction).toBe("off");
    expect(isDefaultSettings(settings)).toBe(true);
  });

  it("restablece solo la sección solicitada", () => {
    const custom = createDefaultSettings();
    custom.background.enabled = true;
    custom.background.sampleColor = { r: 255, g: 255, b: 255 };
    custom.colorReduction.enabled = true;
    custom.adjustments.brightness = 25;
    custom.adjustments.sharpness = 40;
    custom.noiseReduction = "medium";

    const afterBackgroundReset = resetSettingsSection(custom, "background");
    expect(afterBackgroundReset.background.enabled).toBe(false);
    expect(afterBackgroundReset.colorReduction.enabled).toBe(true);
    expect(afterBackgroundReset.adjustments.brightness).toBe(25);

    const afterToneReset = resetSettingsSection(custom, "tone");
    expect(afterToneReset.adjustments.brightness).toBe(0);
    expect(afterToneReset.adjustments.sharpness).toBe(40);

    const afterDetailReset = resetSettingsSection(custom, "detail");
    expect(afterDetailReset.noiseReduction).toBe("off");
    expect(afterDetailReset.adjustments.sharpness).toBe(0);
    expect(afterDetailReset.adjustments.brightness).toBe(25);

    expect(resetSettingsSection(custom, "all")).toEqual(createDefaultSettings());
  });
});
