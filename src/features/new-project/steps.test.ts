import { describe, expect, it } from "vitest";

import { NEW_PROJECT_STEPS } from "./steps";

describe("flujo de nuevo proyecto", () => {
  it("ordena las etapas como Imagen, Procesamiento, Bastidor y Vectorización sin paso de máquina", () => {
    expect(NEW_PROJECT_STEPS.map((step) => step.label)).toEqual([
      "Imagen",
      "Procesamiento",
      "Bastidor",
      "Vectorización",
    ]);
    for (const step of NEW_PROJECT_STEPS) {
      expect(`${step.id} ${step.label}`).not.toMatch(/m[aá]quina|machine/i);
    }
  });

  it("define rutas progresivas nuevas sin la antigua preparación", () => {
    expect(NEW_PROJECT_STEPS.map((step) => step.path)).toEqual([
      "/nuevo-proyecto/imagen",
      "/nuevo-proyecto/procesamiento",
      "/nuevo-proyecto/bastidor",
      "/nuevo-proyecto/vectorizacion",
    ]);
    for (const step of NEW_PROJECT_STEPS) {
      expect(step.path).not.toContain("preparacion");
    }
  });
});
