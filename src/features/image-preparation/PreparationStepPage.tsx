import {
  useEffect,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
} from "react";
import { Link, Navigate } from "react-router";
import { ArrowLeft, RotateCcw } from "lucide-react";
import { toast } from "sonner";

import { findHoopPreset } from "../../domain/hoops";
import { isDefaultSettings, isDetailNeutral } from "../../domain/imageSettings";
import { sampleImageColor } from "../../services/imageService";
import { buildPreviewUrl } from "../../services/previewUrl";
import { useProjectStore } from "../../stores/projectStore";
import { toUiError } from "../../types/errors";
import {
  formatArea,
  formatDimensionsPx,
  formatImageFormat,
  rgbToHex,
} from "../../utils/format";
import { isDesignOverArea, type NormalizedPoint } from "../../utils/geometry";
import BackgroundPanel from "./panels/BackgroundPanel";
import ColorPanel from "./panels/ColorPanel";
import DetailPanel from "./panels/DetailPanel";
import TonePanel from "./panels/TonePanel";
import PreviewCompare, { type PreviewViewMode } from "./PreviewCompare";
import { usePreviewRunner } from "./usePreviewRunner";
import "./preparation.css";

type PanelTabId = "background" | "color" | "tone" | "detail";

const PANEL_TABS: Array<{ id: PanelTabId; label: string }> = [
  { id: "background", label: "Fondo" },
  { id: "color", label: "Color" },
  { id: "tone", label: "Tono" },
  { id: "detail", label: "Detalle" },
];

/**
 * Paso 3 del flujo: preparación no destructiva de la imagen.
 *
 * La previsualización ocupa el área principal y los ajustes se agrupan en
 * pestañas (Fondo, Color, Tono, Detalle). Cada cambio actualiza los ajustes
 * tipados del store y el hook `usePreviewRunner` solicita a Rust una nueva
 * vista previa con debounce; las respuestas obsoletas se descartan.
 */
export default function PreparationStepPage() {
  const source = useProjectStore((state) => state.source);
  const selectedHoopId = useProjectStore((state) => state.selectedHoopId);
  const designSize = useProjectStore((state) => state.designSize);
  const settings = useProjectStore((state) => state.settings);
  const preview = useProjectStore((state) => state.preview);
  const isProcessing = useProjectStore((state) => state.isProcessing);
  const processingError = useProjectStore((state) => state.processingError);
  const setBackground = useProjectStore((state) => state.setBackground);
  const setColorReduction = useProjectStore((state) => state.setColorReduction);
  const setAdjustments = useProjectStore((state) => state.setAdjustments);
  const setNoiseReduction = useProjectStore((state) => state.setNoiseReduction);
  const resetSection = useProjectStore((state) => state.resetSection);
  const runPreview = useProjectStore((state) => state.runPreview);

  const [activePanel, setActivePanel] = useState<PanelTabId>("background");
  const [viewMode, setViewMode] = useState<PreviewViewMode>("compare");
  const [comparePercent, setComparePercent] = useState(50);
  const [isSampling, setIsSampling] = useState(false);

  usePreviewRunner(source?.sourceId ?? null, settings);

  useEffect(() => {
    if (!isSampling) return;
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setIsSampling(false);
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isSampling]);

  if (!source) {
    return <Navigate to="/nuevo-proyecto/imagen" replace />;
  }

  const hoop = findHoopPreset(selectedHoopId);
  if (!hoop) {
    return <Navigate to="/nuevo-proyecto/bastidor" replace />;
  }

  const originalUrl = buildPreviewUrl(source.sourceId, "original", 0);
  const resultUrl = preview
    ? buildPreviewUrl(source.sourceId, "result", preview.revision)
    : originalUrl;
  const previewAspect = preview
    ? preview.previewWidth / preview.previewHeight
    : source.width / source.height;
  const isOver = isDesignOverArea(designSize, hoop.widthMm, hoop.heightMm);

  function handleTabKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>) {
    if (event.key !== "ArrowRight" && event.key !== "ArrowLeft") return;
    event.preventDefault();
    const currentIndex = PANEL_TABS.findIndex((tab) => tab.id === activePanel);
    const direction = event.key === "ArrowRight" ? 1 : -1;
    const nextIndex = (currentIndex + direction + PANEL_TABS.length) % PANEL_TABS.length;
    const nextTab = PANEL_TABS[nextIndex];
    setActivePanel(nextTab.id);
    document.getElementById(`panel-tab-${nextTab.id}`)?.focus();
  }

  function startSampling() {
    setViewMode("original");
    setIsSampling(true);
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
      toast.success(`Color de fondo tomado: ${rgbToHex(sampled)}`);
    } catch (error) {
      toast.error(toUiError(error).message);
    }
  }

  function handleResetAll() {
    setIsSampling(false);
    resetSection("all");
  }

  return (
    <div className="prep-page">
      <header className="page-head">
        <div>
          <h1 className="page-head__title">Preparar imagen</h1>
          <p className="page-head__text">
            {source.fileName} · {formatDimensionsPx(source.width, source.height)} ·{" "}
            {formatImageFormat(source.format)} · {hoop.name} (
            {formatArea(hoop.widthMm, hoop.heightMm)})
          </p>
        </div>
        <div className="page-actions">
          <Link to="/nuevo-proyecto/bastidor" className="btn btn--secondary">
            <ArrowLeft size={15} aria-hidden="true" />
            Volver al bastidor
          </Link>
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

      {isOver && designSize && (
        <div className="banner banner--warning" role="status">
          El diseño preparado ({formatArea(designSize.widthMm, designSize.heightMm)})
          supera el área útil seleccionada ({formatArea(hoop.widthMm, hoop.heightMm)}).
          Puedes volver al bastidor para reducir el tamaño.
        </div>
      )}

      <div className="prep-layout">
        <section
          className="card prep-preview"
          aria-label="Previsualización y comparación"
        >
          <div className="prep-toolbar">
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
                  onClick={() => setViewMode(mode.id)}
                >
                  {mode.label}
                </button>
              ))}
            </div>
            <div className="prep-toolbar__meta" role="status" aria-live="polite">
              {isProcessing
                ? "Procesando…"
                : preview
                  ? `${preview.previewWidth} × ${preview.previewHeight} px · ${
                      preview.hasTransparency
                        ? "Con transparencia"
                        : "Sin transparencia"
                    }`
                  : "Preparando vista previa…"}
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
              viewMode={viewMode}
              comparePercent={comparePercent}
              onComparePercentChange={setComparePercent}
              isSampling={isSampling}
              onSample={(point) => void handleSample(point)}
            />
          </div>
        </section>
        <section className="card prep-panel" aria-label="Ajustes de preparación">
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
                onPatch={setBackground}
                onToggleSampling={startSampling}
                onCancelSampling={() => setIsSampling(false)}
                onClearSample={() => setBackground({ sampleColor: null })}
                onReset={() => {
                  resetSection("background");
                  setIsSampling(false);
                }}
              />
            )}
            {activePanel === "color" && (
              <ColorPanel
                colorReduction={settings.colorReduction}
                palette={preview?.palette ?? []}
                colorCount={preview?.colorCount ?? 0}
                isProcessing={isProcessing}
                onPatch={setColorReduction}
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
            Los ajustes se aplican sobre una copia derivada; la imagen original
            permanece intacta.
          </p>
        </section>
      </div>
    </div>
  );
}
