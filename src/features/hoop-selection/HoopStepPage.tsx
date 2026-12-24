import { Link, Navigate } from "react-router";
import { ArrowLeft, ArrowRight, Star } from "lucide-react";

import { HOOP_PRESETS, findHoopPreset, sortHoopPresets } from "../../domain/hoops";
import { buildPreviewUrl } from "../../services/previewUrl";
import { useHoopFavoritesStore } from "../../stores/hoopFavoritesStore";
import { useProjectStore } from "../../stores/projectStore";
import {
  formatArea,
  formatAreaWithCentimeters,
  formatDimensionsPx,
  formatMillimetersToCentimeters,
} from "../../utils/format";
import {
  designFromHeight,
  designFromWidth,
  imageAspectFromPixels,
  isDesignOverArea,
} from "../../utils/geometry";
import DimensionField from "./DimensionField";
import HoopPreview from "./HoopPreview";
import "../../styles/hoop.css";

/**
 * Paso 3 del flujo: selección del área útil de bastidor y tamaño del diseño.
 *
 * No se solicita elegir máquina: la compatibilidad documentada (PE460L /
 * BP1430L) se muestra como metadato y las áreas no confirmadas se marcan como
 * tales. El ajuste inicial conserva la proporción y centra la imagen; el
 * usuario puede cambiar ancho o alto sin deformarla.
 */
export default function HoopStepPage() {
  const source = useProjectStore((state) => state.source);
  const selectedHoopId = useProjectStore((state) => state.selectedHoopId);
  const designSize = useProjectStore((state) => state.designSize);
  const selectHoop = useProjectStore((state) => state.selectHoop);
  const setDesignSize = useProjectStore((state) => state.setDesignSize);
  const favoriteIds = useHoopFavoritesStore((state) => state.favoriteIds);
  const toggleFavorite = useHoopFavoritesStore((state) => state.toggleFavorite);

  if (!source) {
    return <Navigate to="/nuevo-proyecto/imagen" replace />;
  }

  const selectedHoop = findHoopPreset(selectedHoopId);
  const sortedPresets = sortHoopPresets(HOOP_PRESETS, favoriteIds);
  const imageAspect = imageAspectFromPixels(source.width, source.height);
  const isOver = selectedHoop
    ? isDesignOverArea(designSize, selectedHoop.widthMm, selectedHoop.heightMm)
    : false;

  return (
    <div className="hoop-step">
      <header className="page-head">
        <div>
          <h1 className="page-head__title">Elegir bastidor</h1>
          <p className="page-head__text">
            Selecciona el área útil donde se bordará el diseño.
          </p>
        </div>
        <div className="page-actions">
          <Link to="/nuevo-proyecto/procesamiento" className="btn btn--secondary">
            <ArrowLeft size={15} aria-hidden="true" />
            Volver al procesamiento
          </Link>
          {selectedHoop && designSize ? (
            <Link to="/nuevo-proyecto/vectorizacion" className="btn btn--primary">
              Continuar a vectorización
              <ArrowRight size={15} aria-hidden="true" />
            </Link>
          ) : (
            <button
              type="button"
              className="btn btn--primary"
              disabled
              title="Selecciona un bastidor y define el tamaño del diseño"
            >
              Continuar a vectorización
              <ArrowRight size={15} aria-hidden="true" />
            </button>
          )}
        </div>
      </header>

      <div className="hoop-layout">
        <section className="card hoop-stage" aria-label="Área de bastidor seleccionada">
          {!selectedHoop && (
            <div className="empty-state">
              <p className="empty-state__title">Ningún bastidor seleccionado</p>
              <p className="empty-state__text">
                Elige un área del catálogo para ver su tamaño real y ajustar el
                diseño con proporción conservada.
              </p>
            </div>
          )}

          {selectedHoop && designSize && (
            <>
              <header className="hoop-stage__head">
                <div>
                  <h2 className="hoop-stage__title">{selectedHoop.name}</h2>
                  <p className="hoop-stage__area">
                    Área útil:{" "}
                    {formatAreaWithCentimeters(
                      selectedHoop.widthMm,
                      selectedHoop.heightMm,
                    )}
                  </p>
                </div>
              </header>

              <div className="hoop-stage__body">
                <HoopPreview
                  hoop={selectedHoop}
                  designSize={designSize}
                  imageUrl={buildPreviewUrl(source.sourceId, "original", 0)}
                  imageAlt={`Imagen ${source.fileName} colocada dentro del área útil ${formatArea(
                    selectedHoop.widthMm,
                    selectedHoop.heightMm,
                  )}`}
                />

                <div className="hoop-stage__controls">
                  <h3 className="hoop-stage__subtitle">Tamaño del diseño</h3>
                  <p className="field__hint">
                    La dimensión se recalcula automáticamente según la
                    proporción de la imagen{" "}
                    {formatDimensionsPx(source.width, source.height)}.
                  </p>

                  <div className="hoop-size-fields">
                    <DimensionField
                      id="design-width"
                      label="Ancho"
                      valueMm={designSize.widthMm}
                      onCommit={(value) =>
                        setDesignSize(designFromWidth(value, imageAspect))
                      }
                    />
                    <DimensionField
                      id="design-height"
                      label="Alto"
                      valueMm={designSize.heightMm}
                      onCommit={(value) =>
                        setDesignSize(designFromHeight(value, imageAspect))
                      }
                    />
                  </div>


                  <p className="hoop-stage__cm">
                    Equivalencia:{" "}
                    {formatMillimetersToCentimeters(designSize.widthMm)} ×{" "}
                    {formatMillimetersToCentimeters(designSize.heightMm)}
                  </p>

                  {isOver && (
                    <div className="banner banner--warning" role="status">
                      El diseño mide{" "}
                      {formatArea(designSize.widthMm, designSize.heightMm)} y
                      supera el área útil de{" "}
                      {formatArea(selectedHoop.widthMm, selectedHoop.heightMm)}.
                      Reduce el tamaño o elige un bastidor mayor.
                    </div>
                  )}
                </div>
              </div>
            </>
          )}
        </section>

        <aside className="card hoop-catalog" aria-labelledby="hoop-catalog-heading">
          <header className="hoop-catalog__head">
            <h2 className="hoop-catalog__title" id="hoop-catalog-heading">
              Catálogo de áreas
            </h2>
            <p className="field__hint">
              Los favoritos guardan tus preferencias y aparecen primero.
            </p>
          </header>

          <ul className="hoop-list">
            {sortedPresets.map((preset) => {
              const isSelected = preset.id === selectedHoopId;
              const isFavorite = favoriteIds.includes(preset.id);
              return (
                <li
                  className={`hoop-list__item${isSelected ? " is-selected" : ""}`}
                  key={preset.id}
                >
                  <button
                    type="button"
                    className="hoop-option"
                    aria-pressed={isSelected}
                    onClick={() => selectHoop(preset)}
                  >
                    <span className="hoop-option__top">
                      <strong>{preset.name}</strong>
                      <span className="hoop-option__dims">
                        {formatArea(preset.widthMm, preset.heightMm)}
                      </span>
                    </span>
                    <span className="hoop-option__cm">
                      {formatMillimetersToCentimeters(preset.widthMm)} ×{" "}
                      {formatMillimetersToCentimeters(preset.heightMm)}
                    </span>
                  </button>
                  <button
                    type="button"
                    className="icon-button hoop-favorite"
                    aria-pressed={isFavorite}
                    aria-label={
                      isFavorite
                        ? `Quitar ${preset.name} de favoritos`
                        : `Añadir ${preset.name} a favoritos`
                    }
                    title={isFavorite ? "Quitar de favoritos" : "Añadir a favoritos"}
                    onClick={() => toggleFavorite(preset.id)}
                  >
                    <Star
                      size={16}
                      fill={isFavorite ? "currentColor" : "none"}
                      aria-hidden="true"
                    />
                  </button>
                </li>
              );
            })}
          </ul>
        </aside>
      </div>
    </div>
  );
}
