export type NewProjectStepId = "import" | "hoop" | "prepare";

export interface NewProjectStep {
  id: NewProjectStepId;
  path: string;
  label: string;
}

/**
 * Pasos del flujo de creación de proyecto.
 *
 * No existe un paso de selección de máquina: el bastidor se elige por su área
 * útil documentada y la compatibilidad se muestra como metadato.
 */
export const NEW_PROJECT_STEPS: NewProjectStep[] = [
  { id: "import", path: "/nuevo-proyecto/imagen", label: "Imagen" },
  { id: "hoop", path: "/nuevo-proyecto/bastidor", label: "Bastidor" },
  { id: "prepare", path: "/nuevo-proyecto/preparacion", label: "Preparación" },
];
