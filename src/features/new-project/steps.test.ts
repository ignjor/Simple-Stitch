import { describe, expect, it } from "vitest";

import { NEW_PROJECT_STEPS } from "./steps";

describe("flujo de nuevo proyecto", () => {
  it("no incluye un paso de selección de máquina", () => {
    expect(NEW_PROJECT_STEPS.map((step) => step.label)).toEqual([
      "Imagen",
      "Bastidor",
      "Preparación",
    ]);
    for (const step of NEW_PROJECT_STEPS) {
      expect(`${step.id} ${step.label}`).not.toMatch(/m[aá]quina|machine/i);
    }
  });

  it("define rutas progresivas dentro de la misma ventana", () => {
    expect(NEW_PROJECT_STEPS.map((step) => step.path)).toEqual([
      "/nuevo-proyecto/imagen",
      "/nuevo-proyecto/bastidor",
      "/nuevo-proyecto/preparacion",
    ]);
  });
});
