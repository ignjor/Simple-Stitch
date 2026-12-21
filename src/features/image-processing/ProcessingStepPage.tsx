import {
  useEffect,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
} from "react";
import { Link, Navigate, useNavigate } from "react-router";
import {
  ArrowLeft,
  ArrowRight,
  Eraser,
  Hand,
  Lasso,
  LassoSelect,
  Paintbrush,
  Redo2,
  RotateCcw,
  Undo2,
  X,
} from "lucide-react";
import { toast } from "sonner";

import {
  canDeleteColorsInSelection,
  canMergeColorsInSelection,
  clearColorWorkspaceSelection,
  colorsEqual,
  createColorWorkspaceState,
  pruneColorWorkspaceForPalette,
  resolveSelectedPaletteColors,
  selectColorInWorkspace,
  setColorWorkspaceLasso,
  setColorWorkspaceMode,
  swapColorWorkspaceMerge,
  type ColorOperationMode,
  type ColorWorkspaceState,
} from "../../domain/colorSelection";
import { isDefaultSettings, isDetailNeutral } from "../../domain/imageSettings";
import { sampleImageColor } from "../../services/imageService";
import { buildPreviewUrl } from "../../services/previewUrl";
import { useProjectStore } from "../../stores/projectStore";
import { toUiError } from "../../types/errors";
import type { EditStrokeTool, RgbaColor } from "../../types/image";
import {
  formatDimensionsPx,
  formatImageFormat,
  rgbToHex,
} from "../../utils/format";
import type { NormalizedPoint } from "../../utils/geometry";
import { isValidLassoPolygon } from "../../utils/lasso";
import BackgroundPanel from "./panels/BackgroundPanel";
import ColorPanel from "./panels/ColorPanel";
import DetailPanel from "./panels/DetailPanel";
import TonePanel from "./panels/TonePanel";
import PreviewCompare, {
  type CanvasTool,
  type PreviewViewMode,
} from "./PreviewCompare";
import { usePreviewRunner } from "./usePreviewRunner";
import "./processing.css";

type PanelTabId = "background" | "color" | "tone" | "detail";

const PANEL_TABS: Array<{ id: PanelTabId; label: string }> = [
  { id: "background", label: "Fondo" },
  { id: "color", label: "Color" },
  { id: "tone", label: "Tono" },
  { id: "detail", label: "Detalle" },
];

const TOOL_OPTIONS: Array<{
  id: CanvasTool;
  label: string;
  icon: typeof Hand;
  title: string;
}> = [
  { id: "pan", label: "Mover", icon: Hand, title: "Desplazar la imagen ampliada" },
  {
    id: "region",
    label: "Región",
    icon: LassoSelect,
    title: "Eliminar una región cerrada haciendo clic en ella",
  },
  {
    id: "lasso",
    label: "Lazo",
    icon: Lasso,
    title: "Dibujar una selección libre alrededor de una zona",
  },
  { id: "erase", label: "Goma", icon: Eraser, title: "Pintar para volver transparente" },
  {
    id: "restore",
    label: "Restaurar",
    icon: Paintbrush,
    title: "Pintar para recuperar los píxeles originales",
  },
];

const BRUSH_SIZE_MIN = 1;
const BRUSH_SIZE_MAX = 200;
const DEFAULT_BRUSH_SIZE = 24;

/**
 * Paso 2 del flujo: procesamiento no destructivo de la imagen.
 *
 * Reúne la eliminación de fondo exterior, la selección de regiones interiores,
 * la goma y la restauración manual, los ajustes de color, tono y detalle y el
 * visor con zoom/pan. Todo se aplica en Rust sobre una copia derivada; el
 * original nunca se modifica y las ediciones de máscara sobreviven a cualquier
 * cambio de ajustes.
 */
export default function ProcessingStepPage() {
  const navigate = useNavigate();
  const source = useProjectStore((state) => state.source);
  const settings = useProjectStore((state) => state.settings);
  const preview = useProjectStore((state) => state.preview);
  const isProcessing = useProjectStore((state) => state.isProcessing);
  const processingError = useProjectStore((state) => state.processingError);
  const canUndo = useProjectStore((state) => state.canUndo);
  const canRedo = useProjectStore((state) => state.canRedo);
  const setBackground = useProjectStore((state) => state.setBackground);
  const setColorReduction = useProjectStore((state) => state.setColorReduction);
  const setAdjustments = useProjectStore((state) => state.setAdjustments);
  const setNoiseReduction = useProjectStore((state) => state.setNoiseReduction);
  const resetSection = useProjectStore((state) => state.resetSection);
  const runPreview = useProjectStore((state) => state.runPreview);
  const applyRegionSelection = useProjectStore(
    (state) => state.applyRegionSelection,
  );
  const applyEditStroke = useProjectStore((state) => state.applyEditStroke);
  const applyColorDeletionInSelection = useProjectStore(
    (state) => state.applyColorDeletionInSelection,
  );
  const applyColorMergeInSelection = useProjectStore(
    (state) => state.applyColorMergeInSelection,
  );
  const undoEdit = useProjectStore((state) => state.undoEdit);
  const redoEdit = useProjectStore((state) => state.redoEdit);

  const [activePanel, setActivePanel] = useState<PanelTabId>("background");
  const [viewMode, setViewMode] = useState<PreviewViewMode>("compare");
  const [comparePercent, setComparePercent] = useState(50);
  const [isSampling, setIsSampling] = useState(false);
  const [activeTool, setActiveTool] = useState<CanvasTool>("pan");
  const [brushSize, setBrushSize] = useState(DEFAULT_BRUSH_SIZE);
  const [canvasResetKey, setCanvasResetKey] = useState(0);
  const [colorWorkspace, setColorWorkspace] = useState<ColorWorkspaceState>(
    createColorWorkspaceState,
  );
  const [isColorOperating, setIsColorOperating] = useState(false);
  const lassoSelection = colorWorkspace.lassoSelection;

  usePreviewRunner(source?.sourceId ?? null, settings);

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      if (isSampling) {
        setIsSampling(false);
        setViewMode("result");
      } else if (activeTool === "lasso" && lassoSelection) {
        setColorWorkspace((state) => setColorWorkspaceLasso(state, null));
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isSampling, activeTool, lassoSelection]);

  useEffect(() => {
    setColorWorkspace(createColorWorkspaceState());
    setIsColorOperating(false);
  }, [source?.sourceId]);

  useEffect(() => {
    const currentPalette = preview?.palette ?? [];
    setColorWorkspace((state) =>
      pruneColorWorkspaceForPalette(state, currentPalette),
    );
  }, [preview?.palette]);

  if (!source) {
    return <Navigate to="/nuevo-proyecto/imagen" replace />;
  }

  const originalUrl = buildPreviewUrl(source.sourceId, "original", 0);
  const resultUrl = preview
    ? buildPreviewUrl(source.sourceId, "result", preview.revision)
    : originalUrl;
  const previewAspect = preview
    ? preview.previewWidth / preview.previewHeight
    : source.width / source.height;
  const palette = preview?.palette ?? [];
  const selectedPaletteColors = resolveSelectedPaletteColors(
    colorWorkspace.selectedColors,
    palette,
  );
  const hasValidLasso = isValidLassoPolygon(lassoSelection);
  const colorOperationBusy = isProcessing || isColorOperating;
  const canDeleteColors = canDeleteColorsInSelection({
    colorReductionEnabled: settings.colorReduction.enabled,
    hasPalette: palette.length > 0,
    hasLassoSelection: hasValidLasso,
    selectedColorCount: selectedPaletteColors.length,
    isProcessing: colorOperationBusy,
  });
  const canMergeColors = canMergeColorsInSelection({
    colorReductionEnabled: settings.colorReduction.enabled,
    hasPalette: palette.length > 0,
    hasLassoSelection: hasValidLasso,
    hasSourceColor: selectedPaletteColors.length >= 1,
    hasTargetColor:
      selectedPaletteColors.length === 2 &&
      !colorsEqual(selectedPaletteColors[0], selectedPaletteColors[1]),
    isProcessing: colorOperationBusy,
  });

  function handleTabKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>) {
    if (event.key !== "ArrowRight" && event.key !== "ArrowLeft") return;
    event.preventDefault();
    const currentIndex = PANEL_TABS.findIndex((tab) => tab.id === activePanel);
    const direction = event.key === "ArrowRight" ? 1 : -1;
    const nextIndex =
      (currentIndex + direction + PANEL_TABS.length) % PANEL_TABS.length;
    const nextTab = PANEL_TABS[nextIndex];
    setActivePanel(nextTab.id);
    document.getElementById(`panel-tab-${nextTab.id}`)?.focus();
  }

  function handleToolChange(tool: CanvasTool) {
    setActiveTool(tool);
    setIsSampling(false);
    if (tool !== "pan" && viewMode === "original") {
      setViewMode("result");
    }
  }

  function handleViewModeChange(mode: PreviewViewMode) {
    setViewMode(mode);
    if (mode === "original" && !isSampling) {
      setActiveTool("pan");
    }
  }

  function startSampling() {
    setActiveTool("pan");
    setViewMode("original");
    setIsSampling(true);
  }

  function cancelSampling() {
    setIsSampling(false);
    setViewMode("result");
  }

  async function handleSample(point: NormalizedPoint) {
    if (!source || !isSampling) return;
    try {
      const sampled = await sampleImageColor(source.sourceId, point.x, point.y);
      setBackground({
        sampleColor: { r: sampled.r, g: sampled.g, b: sampled.b },
        enabled: true,
      });
      setIsSampling(false);
      setViewMode("result");
      toast.success(`Color de fondo tomado: ${rgbToHex(sampled)}`);
    } catch (error) {
      toast.error(toUiError(error).message);
    }
  }

  async function handleRegionSelect(point: NormalizedPoint) {
    const outcome = await applyRegionSelection(point);
    if (outcome && outcome.changedPixels === 0) {
      toast.info("La zona seleccionada no tiene píxeles que eliminar.");
    }
  }

  async function handleStrokeCommit(
    tool: EditStrokeTool,
    points: NormalizedPoint[],
  ) {
    const outcome = await applyEditStroke(tool, brushSize, points);
    if (!outcome) {
      // La edición falló: descarta el trazo provisional del canvas.
      setCanvasResetKey((value) => value + 1);
    }
  }

  function handleLassoComplete(points: NormalizedPoint[]) {
    setColorWorkspace((state) => setColorWorkspaceLasso(state, points));
  }

  function handleClearLasso() {
    setColorWorkspace((state) => setColorWorkspaceLasso(state, null));
  }

  function handleColorModeChange(mode: ColorOperationMode) {
    setColorWorkspace((state) => setColorWorkspaceMode(state, mode));
  }

  function handleSelectPaletteColor(color: RgbaColor) {
    setColorWorkspace((state) => selectColorInWorkspace(state, color));
  }

  function handleClearSelectedColors() {
    setColorWorkspace(clearColorWorkspaceSelection);
  }

  function handleSwapMergeColors() {
    setColorWorkspace(swapColorWorkspaceMerge);
  }

  async function handleDeleteColorsInSelection() {
    if (
      !isValidLassoPolygon(lassoSelection) ||
      selectedPaletteColors.length === 0
    ) {
      return;
    }
    const colors: RgbaColor[] = selectedPaletteColors.map((color) => ({
      r: color.r,
      g: color.g,
      b: color.b,
      a: color.a,
    }));
    setIsColorOperating(true);
    try {
      const outcome = await applyColorDeletionInSelection(lassoSelection, colors);
      if (!outcome) {
        toast.error("No se pudieron eliminar los colores en la selección.");
        return;
      }
      if (outcome.changedPixels === 0) {
        toast.info(
          "No se encontraron píxeles de esos colores dentro del área seleccionada.",
        );
        return;
      }
      const pixelLabel = outcome.changedPixels === 1 ? "píxel" : "píxeles";
      const colorSummary =
        colors.length === 1 ? rgbToHex(colors[0]) : `${colors.length} colores`;
      toast.success(
        `Se eliminaron ${outcome.changedPixels} ${pixelLabel} de ${colorSummary} dentro de la selección.`,
      );
    } finally {
      setIsColorOperating(false);
    }
  }

  async function handleMergeColorsInSelection() {
    if (
      !isValidLassoPolygon(lassoSelection) ||
      selectedPaletteColors.length < 2
    ) {
      return;
    }
    const [origin, target] = selectedPaletteColors;
    if (!origin || !target || colorsEqual(origin, target)) return;
    const source: RgbaColor = {
      r: origin.r,
      g: origin.g,
      b: origin.b,
      a: origin.a,
    };
    const destination: RgbaColor = {
      r: target.r,
      g: target.g,
      b: target.b,
      a: target.a,
    };
    setIsColorOperating(true);
    try {
      const outcome = await applyColorMergeInSelection(
        lassoSelection,
        source,
        destination,
      );
      if (!outcome) {
        toast.error("No se pudo unir los colores en la selección.");
        return;
      }
      if (outcome.changedPixels === 0) {
        toast.info(
          "No se encontraron píxeles del color de origen dentro del área seleccionada.",
        );
        return;
      }
      const pixelLabel = outcome.changedPixels === 1 ? "píxel" : "píxeles";
      toast.success(
        `Se convirtieron ${outcome.changedPixels} ${pixelLabel} de ${rgbToHex(source)} en ${rgbToHex(destination)} dentro de la selección.`,
      );
    } finally {
      setIsColorOperating(false);
    }
  }

  function handleResetAll() {
    setIsSampling(false);
    resetSection("all");
  }

  const isBrushTool = activeTool === "erase" || activeTool === "restore";
  const isRegionToolActive = !isSampling && activeTool === "region";

  return (
    <div className="prep-page">
      <header className="page-head">
        <div>
          <h1 className="page-head__title">Procesar imagen</h1>
          <p className="page-head__text">
            {source.fileName} · {formatDimensionsPx(source.width, source.height)}{" "}
            · {formatImageFormat(source.format)}
          </p>
        </div>
        <div className="page-actions">
          <Link to="/nuevo-proyecto/imagen" className="btn btn--secondary">
            <ArrowLeft size={15} aria-hidden="true" />
            Volver a la imagen
          </Link>
          <button
            type="button"
            className="btn btn--primary"
            onClick={() => navigate("/nuevo-proyecto/bastidor")}
          >
            Continuar al bastidor
            <ArrowRight size={15} aria-hidden="true" />
          </button>
          <button
            type="button"
            className="btn btn--ghost"
            onClick={handleResetAll}
            disabled={isDefaultSettings(settings) || isSampling}
          >
            <RotateCcw size={14} aria-hidden="true" />
            Restablecer ajustes
          </button>
        </div>
      </header>

      <div className="prep-layout">
        <section
          className="card prep-preview"
          aria-label="Previsualización y edición"
        >
          <div className="prep-toolbar">
            <div className="prep-toolbar__row">
              <div className="segmented" role="group" aria-label="Modo de vista">
                {(
                  [
                    { id: "compare", label: "Comparar" },
                    { id: "result", label: "Resultado" },
                    { id: "original", label: "Original" },
                  ] as Array<{ id: PreviewViewMode; label: string }>
                ).map((mode) => (
                  <button
                    key={mode.id}
                    type="button"
                    className={`segmented__button${
                      viewMode === mode.id ? " is-active" : ""
                    }`}
                    aria-pressed={viewMode === mode.id}
                    onClick={() => handleViewModeChange(mode.id)}
                  >
                    {mode.label}
                  </button>
                ))}
              </div>
              <div className="prep-toolbar__meta" role="status" aria-live="polite">
                {preview
                  ? `${preview.previewWidth} × ${preview.previewHeight} px · ${
                      preview.hasTransparency
                        ? "Con transparencia"
                        : "Sin transparencia"
                    }`
                  : ""}
              </div>
            </div>

            <div className="prep-toolbar__row prep-toolbar__row--tools">
              <div
                className="segmented prep-tools"
                role="group"
                aria-label="Herramienta de edición"
              >
                {TOOL_OPTIONS.map((tool) => {
                  const Icon = tool.icon;
                  const isActive = !isSampling && activeTool === tool.id;
                  return (
                    <button
                      key={tool.id}
                      type="button"
                      className={`segmented__button prep-tool${
                        isActive ? " is-active" : ""
                      }`}
                      aria-pressed={isActive}
                      title={tool.title}
                      onClick={() => handleToolChange(tool.id)}
                    >
                      <Icon size={14} aria-hidden="true" />
                      {tool.label}
                    </button>
                  );
                })}
              </div>

              {isBrushTool && (
                <div className="prep-brush">
                  <label className="field__label" htmlFor="brush-size">
                    Tamaño
                  </label>
                  <input
                    id="brush-size"
                    className="slider prep-brush__slider"
                    type="range"
                    min={BRUSH_SIZE_MIN}
                    max={BRUSH_SIZE_MAX}
                    step={1}
                    value={brushSize}
                    aria-valuetext={`${brushSize} píxeles`}
                    onChange={(event) => setBrushSize(Number(event.target.value))}
                  />
                  <output className="prep-brush__value" htmlFor="brush-size">
                    {brushSize} px
                  </output>
                </div>
              )}

              {(activeTool === "lasso" || lassoSelection) && (
                <button
                  type="button"
                  className="btn btn--ghost btn--sm prep-lasso-clear"
                  onClick={handleClearLasso}
                  disabled={!lassoSelection}
                  title="Quitar la selección del lazo"
                >
                  <X size={13} aria-hidden="true" />
                  Limpiar lazo
                </button>
              )}

              <div
                className="prep-history"
                role="group"
                aria-label="Historial de edición"
              >
                <button
                  type="button"
                  className="btn btn--ghost btn--icon btn--sm"
                  aria-label="Deshacer"
                  title="Deshacer última edición"
                  disabled={!canUndo}
                  onClick={() => void undoEdit()}
                >
                  <Undo2 size={15} aria-hidden="true" />
                </button>
                <button
                  type="button"
                  className="btn btn--ghost btn--icon btn--sm"
                  aria-label="Rehacer"
                  title="Rehacer edición"
                  disabled={!canRedo}
                  onClick={() => void redoEdit()}
                >
                  <Redo2 size={15} aria-hidden="true" />
                </button>
              </div>
            </div>
          </div>

          {processingError && (
            <div className="banner banner--error prep-error" role="alert">
              <span>{processingError.message}</span>
              <button
                type="button"
                className="btn btn--secondary btn--sm"
                onClick={() => void runPreview()}
              >
                Reintentar
              </button>
            </div>
          )}

          <div className="prep-preview__stage">
            <PreviewCompare
              originalUrl={originalUrl}
              resultUrl={resultUrl}
              imageAspectRatio={previewAspect}
              imageWidth={source.width}
              imageHeight={source.height}
              viewMode={viewMode}
              comparePercent={comparePercent}
              onComparePercentChange={setComparePercent}
              isSampling={isSampling}
              onSample={(point) => void handleSample(point)}
              activeTool={activeTool}
              brushSize={brushSize}
              preservePaletteColors={settings.colorReduction.enabled}
              resetSignal={canvasResetKey}
              isProcessing={isProcessing}
              onRegionSelect={(point) => void handleRegionSelect(point)}
              onStrokeCommit={(tool, points) =>
                void handleStrokeCommit(tool, points)
              }
              lassoSelection={lassoSelection}
              onLassoComplete={handleLassoComplete}
            />
          </div>
        </section>

        <section className="card prep-panel" aria-label="Ajustes de procesamiento">
          <div className="prep-tabs" role="tablist" aria-label="Secciones de ajustes">
            {PANEL_TABS.map((tab) => {
              const isActive = tab.id === activePanel;
              return (
                <button
                  key={tab.id}
                  id={`panel-tab-${tab.id}`}
                  type="button"
                  role="tab"
                  className={`prep-tab${isActive ? " is-active" : ""}`}
                  aria-selected={isActive}
                  aria-controls={`panel-${tab.id}`}
                  tabIndex={isActive ? 0 : -1}
                  onClick={() => setActivePanel(tab.id)}
                  onKeyDown={handleTabKeyDown}
                >
                  {tab.label}
                </button>
              );
            })}
          </div>

          <div
            id={`panel-${activePanel}`}
            role="tabpanel"
            aria-labelledby={`panel-tab-${activePanel}`}
            className="prep-panel__body"
          >
            {activePanel === "background" && (
              <BackgroundPanel
                background={settings.background}
                isSampling={isSampling}
                canSample
                isRegionToolActive={isRegionToolActive}
                onPatch={setBackground}
                onToggleSampling={startSampling}
                onCancelSampling={cancelSampling}
                onClearSample={() => setBackground({ sampleColor: null })}
                onToggleRegionTool={() =>
                  handleToolChange(isRegionToolActive ? "pan" : "region")
                }
                onReset={() => {
                  resetSection("background");
                  setIsSampling(false);
                }}
              />
            )}
            {activePanel === "color" && (
              <ColorPanel
                colorReduction={settings.colorReduction}
                palette={palette}
                colorCount={preview?.colorCount ?? 0}
                isProcessing={colorOperationBusy}
                mode={colorWorkspace.mode}
                selectedColors={selectedPaletteColors}
                hasLassoSelection={hasValidLasso}
                canDeleteInSelection={canDeleteColors}
                canMergeInSelection={canMergeColors}
                onPatch={setColorReduction}
                onModeChange={handleColorModeChange}
                onSelectColor={handleSelectPaletteColor}
                onClearSelection={handleClearSelectedColors}
                onSwapMergeColors={handleSwapMergeColors}
                onDeleteColorsInSelection={() => void handleDeleteColorsInSelection()}
                onMergeColorsInSelection={() => void handleMergeColorsInSelection()}
                onReset={() => resetSection("color")}
              />
            )}
            {activePanel === "tone" && (
              <TonePanel
                adjustments={settings.adjustments}
                onPatch={setAdjustments}
                onReset={() => resetSection("tone")}
              />
            )}
            {activePanel === "detail" && (
              <DetailPanel
                noiseReduction={settings.noiseReduction}
                sharpness={settings.adjustments.sharpness}
                isNeutral={isDetailNeutral(settings)}
                onNoiseChange={setNoiseReduction}
                onSharpnessChange={(value) => setAdjustments({ sharpness: value })}
                onReset={() => resetSection("detail")}
              />
            )}
          </div>

          <p className="prep-panel__note">
            Las eliminaciones, la goma y la restauración viven en una máscara
            editable; cambiar color, tono o detalle no las destruye. Las
            eliminaciones y uniones de color por lazo se aplican sobre el
            resultado cuantizado y se conservan en el mismo historial. La imagen
            original permanece intacta.
          </p>
        </section>
      </div>
    </div>
  );
}
