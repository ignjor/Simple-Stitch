export type HoopCategory = "small" | "standard" | "large";
export type TargetMachine = "PE460L" | "BP1430L";
export type ModelCompatibilityStatus = "documented" | "unverified" | "incompatible";

export interface HoopModelCompatibility {
  model: TargetMachine;
  status: ModelCompatibilityStatus;
  note: string;
}

/**
 * Área de bordado utilizable documentada por Brother.
 *
 * `compatibleModels` solo incluye máquinas con compatibilidad documentada; la
 * compatibilidad no confirmada se conserva en `compatibility` con estado
 * `unverified` y nunca se presenta como compatible.
 */
export interface HoopPreset {
  id: string;
  name: string;
  widthMm: number;
  heightMm: number;
  category: HoopCategory;
  compatibleModels: TargetMachine[];
  compatibilityStatus: "documented" | "unverified";
  notes?: string;
  compatibility: HoopModelCompatibility[];
}

/**
 * Catálogo inicial de áreas de bordado (fuente: DATA/DATA.md).
 *
 * No incluye 170 × 100 mm como área continua (es un bastidor físico de
 * reposicionamiento de la PE460L) ni 360 × 360 mm (no corresponde a las
 * máquinas objetivo).
 */
export const HOOP_PRESETS: HoopPreset[] = [
  {
    id: "hoop-20x60",
    name: "Bastidor pequeño 20 × 60",
    widthMm: 20,
    heightMm: 60,
    category: "small",
    compatibleModels: ["PE460L"],
    compatibilityStatus: "documented",
    notes:
      "Área de bordado documentada del bastidor pequeño de la PE460L. La compatibilidad con la BP1430L no está confirmada.",
    compatibility: [
      {
        model: "PE460L",
        status: "documented",
        note: "Área de bordado del bastidor pequeño.",
      },
      {
        model: "BP1430L",
        status: "unverified",
        note: "Compatibilidad no confirmada.",
      },
    ],
  },
  {
    id: "hoop-30x50",
    name: "Bastidor pequeño 30 × 50",
    widthMm: 30,
    heightMm: 50,
    category: "small",
    compatibleModels: ["PE460L"],
    compatibilityStatus: "documented",
    notes:
      "Área alternativa documentada del bastidor pequeño de la PE460L. La compatibilidad con la BP1430L no está confirmada.",
    compatibility: [
      {
        model: "PE460L",
        status: "documented",
        note: "Área alternativa del bastidor pequeño.",
      },
      {
        model: "BP1430L",
        status: "unverified",
        note: "Compatibilidad no confirmada.",
      },
    ],
  },
  {
    id: "hoop-40x30",
    name: "Bastidor pequeño 40 × 30",
    widthMm: 40,
    heightMm: 30,
    category: "small",
    compatibleModels: ["PE460L"],
    compatibilityStatus: "documented",
    notes:
      "Área alternativa documentada del bastidor pequeño de la PE460L. La compatibilidad con la BP1430L no está confirmada.",
    compatibility: [
      {
        model: "PE460L",
        status: "documented",
        note: "Área alternativa del bastidor pequeño.",
      },
      {
        model: "BP1430L",
        status: "unverified",
        note: "Compatibilidad no confirmada.",
      },
    ],
  },
  {
    id: "hoop-100x100",
    name: "Bastidor 100 × 100",
    widthMm: 100,
    heightMm: 100,
    category: "standard",
    compatibleModels: ["PE460L", "BP1430L"],
    compatibilityStatus: "documented",
    notes: "Área común confirmada para ambas máquinas.",
    compatibility: [
      {
        model: "PE460L",
        status: "documented",
        note: "Área máxima de patrón de la PE460L.",
      },
      {
        model: "BP1430L",
        status: "documented",
        note: "Bastidor incluido en la BP1430L.",
      },
    ],
  },
  {
    id: "hoop-130x180",
    name: "Bastidor grande 130 × 180",
    widthMm: 130,
    heightMm: 180,
    category: "large",
    compatibleModels: ["BP1430L"],
    compatibilityStatus: "documented",
    notes:
      "Bastidor incluido en la BP1430L. No compatible como patrón continuo en la PE460L.",
    compatibility: [
      {
        model: "PE460L",
        status: "incompatible",
        note: "No compatible como patrón continuo.",
      },
      {
        model: "BP1430L",
        status: "documented",
        note: "Bastidor incluido en la BP1430L.",
      },
    ],
  },
  {
    id: "hoop-160x260",
    name: "Bastidor grande 160 × 260",
    widthMm: 160,
    heightMm: 260,
    category: "large",
    compatibleModels: ["BP1430L"],
    compatibilityStatus: "documented",
    notes: "Área máxima de bordado documentada para la BP1430L. No compatible con la PE460L.",
    compatibility: [
      {
        model: "PE460L",
        status: "incompatible",
        note: "No compatible: supera el área máxima.",
      },
      {
        model: "BP1430L",
        status: "documented",
        note: "Área máxima de bordado de la BP1430L.",
      },
    ],
  },
];

export const COMPATIBILITY_STATUS_LABELS: Record<ModelCompatibilityStatus, string> = {
  documented: "Documentado",
  unverified: "No confirmado",
  incompatible: "No compatible",
};

/**
 * Ordena el catálogo: favoritos primero y el resto después, conservando en
 * ambos grupos el orden estable del catálogo original.
 */
export function sortHoopPresets(
  presets: readonly HoopPreset[],
  favoriteIds: readonly string[],
): HoopPreset[] {
  const favoriteSet = new Set(favoriteIds);
  const favorites = presets.filter((preset) => favoriteSet.has(preset.id));
  const others = presets.filter((preset) => !favoriteSet.has(preset.id));
  return [...favorites, ...others];
}

export function findHoopPreset(hoopId: string | null | undefined): HoopPreset | null {
  if (!hoopId) return null;
  return HOOP_PRESETS.find((preset) => preset.id === hoopId) ?? null;
}

export function summarizeCompatibility(preset: HoopPreset): string {
  return preset.compatibility
    .map(
      (entry) =>
        `${entry.model}: ${COMPATIBILITY_STATUS_LABELS[entry.status].toLowerCase()}`,
    )
    .join(" · ");
}
