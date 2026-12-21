export type NewProjectStepId = "import" | "processing" | "hoop" | "vectorization";

export interface NewProjectStep {
  id: NewProjectStepId;
  path: string;
  label: string;
}

/**
 * Pasos del flujo de creación de proyecto.
 *
 * Orden: imagen → procesamiento → bastidor → vectorización. No existe un paso
 * de selección de máquina: el bastidor se elige por su área útil documentada y
 * la compatibilidad se muestra como metadato.
 */
export const NEW_PROJECT_STEPS: NewProjectStep[] = [
  { id: "import", path: "/nuevo-proyecto/imagen", label: "Imagen" },
  { id: "processing", path: "/nuevo-proyecto/procesamiento", label: "Procesamiento" },
  { id: "hoop", path: "/nuevo-proyecto/bastidor", label: "Bastidor" },
  {
    id: "vectorization",
    path: "/nuevo-proyecto/vectorizacion",
    label: "Vectorización",
  },
];
