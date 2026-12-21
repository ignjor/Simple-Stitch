import { useNavigate } from "react-router";
import { ArrowRight, CheckCircle2, FileImage, ImagePlus, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { pickImagePath } from "../../services/fileDialogService";
import { inspectImage } from "../../services/imageService";
import { buildPreviewUrl } from "../../services/previewUrl";
import { useProjectStore } from "../../stores/projectStore";
import { toUiError } from "../../types/errors";
import {
  formatDimensionsPx,
  formatFileSize,
  formatImageFormat,
} from "../../utils/format";
import "./import.css";

function describeTransparency(hasAlphaChannel: boolean, hasTransparentPixels: boolean) {
  if (hasTransparentPixels) return "Sí, con píxeles transparentes";
  if (hasAlphaChannel) return "Canal alfa presente, sin píxeles transparentes";
  return "Sin transparencia";
}

/**
 * Paso 1 del flujo: selección nativa, validación y decodificación en Rust.
 *
 * La cancelación del diálogo es un resultado normal (no muestra error). El
 * archivo original nunca se modifica; Rust guarda una copia RGBA en memoria.
 */
export default function ImportStepPage() {
  const navigate = useNavigate();
  const source = useProjectStore((state) => state.source);
  const isImporting = useProjectStore((state) => state.isImporting);
  const importError = useProjectStore((state) => state.importError);
  const setImporting = useProjectStore((state) => state.setImporting);
  const setImportError = useProjectStore((state) => state.setImportError);
  const applyImportedImage = useProjectStore((state) => state.applyImportedImage);
  const clearProject = useProjectStore((state) => state.clearProject);

  async function handleSelectImage() {
    setImportError(null);

    let selectedPath: string | null;
    try {
      selectedPath = await pickImagePath();
    } catch (error) {
      const uiError = toUiError(error);
      setImportError({
        code: uiError.code,
        message: "No se pudo abrir el selector de archivos. Inténtalo de nuevo.",
      });
      toast.error("No se pudo abrir el selector de archivos.");
      return;
    }

    if (selectedPath === null) {
      return;
    }

    setImporting(true);
    try {
      const info = await inspectImage(selectedPath);
      applyImportedImage(info);
      toast.success(`Imagen importada: ${info.fileName}`);
    } catch (error) {
      const uiError = toUiError(error);
      setImportError(uiError);
      toast.error(uiError.message);
    } finally {
      setImporting(false);
    }
  }

  function handleClearImage() {
    clearProject();
    setImportError(null);
  }

  return (
    <div className="import-step">
      <header className="page-head">
        <div>
          <h1 className="page-head__title">Importar imagen</h1>
          <p className="page-head__text">
            Puedes seleccionar un archivo PNG, JPG/JPEG o WebP estático.
          </p>
        </div>
      </header>

      {importError && (
        <div className="banner banner--error" role="alert">
          <span>{importError.message}</span>
        </div>
      )}

      {!source && (
        <div className="card">
          <div className="import-empty">
            <div className="import-empty__head">
              <FileImage size={18} aria-hidden="true" />
              <h2 className="import-empty__title">Selecciona una imagen para comenzar</h2>
            </div>
            <p className="import-empty__text">
              Límites: 4096 px
              por lado, 12 megapíxeles y 64 MB.
            </p>
            <button
              type="button"
              className="btn btn--primary"
              onClick={() => void handleSelectImage()}
              disabled={isImporting}
            >
              <ImagePlus size={16} aria-hidden="true" />
              {isImporting ? "Analizando imagen…" : "Seleccionar imagen"}
            </button>
          </div>
        </div>
      )}

      {source && (
        <div className="import-result">
          <section
            className="card import-preview"
            aria-label="Vista previa de la imagen original"
          >
            <div className="import-preview__stage checkerboard">
              <img
                className="import-preview__image"
                src={buildPreviewUrl(source.sourceId, "original", 0)}
                alt={`Vista previa de ${source.fileName}`}
              />
            </div>
            <p className="import-preview__caption">
              Vista previa reducida a{" "}
              {formatDimensionsPx(source.previewWidth, source.previewHeight)}.
            </p>
          </section>

          <section
            className="card import-details"
            aria-labelledby="import-details-heading"
          >
            <header className="import-details__head">
              <span className="import-details__ok" aria-hidden="true">
                <CheckCircle2 size={18} />
              </span>
              <div>
                <h2 className="import-details__title" id="import-details-heading">
                  {source.fileName}
                </h2>
                <p className="import-details__subtitle">
                  Imagen validada y lista para editar.
                </p>
              </div>
            </header>

            <dl className="meta-list">
              <div className="meta-list__row">
                <dt>Tipo detectado</dt>
                <dd>{formatImageFormat(source.format)}</dd>
              </div>
              <div className="meta-list__row">
                <dt>Dimensiones</dt>
                <dd>{formatDimensionsPx(source.width, source.height)}</dd>
              </div>
              <div className="meta-list__row">
                <dt>Transparencia</dt>
                <dd>
                  {describeTransparency(
                    source.hasAlphaChannel,
                    source.hasTransparentPixels,
                  )}
                </dd>
              </div>
              <div className="meta-list__row">
                <dt>Tamaño</dt>
                <dd>{formatFileSize(source.fileSizeBytes)}</dd>
              </div>
            </dl>

            <div className="import-details__actions">
              <button
                type="button"
                className="btn btn--primary"
                onClick={() => navigate("/nuevo-proyecto/procesamiento")}
              >
                Continuar al procesamiento
                <ArrowRight size={15} aria-hidden="true" />
              </button>
              <button
                type="button"
                className="btn btn--secondary"
                onClick={() => void handleSelectImage()}
                disabled={isImporting}
              >
                <ImagePlus size={15} aria-hidden="true" />
                {isImporting ? "Analizando imagen…" : "Cambiar imagen"}
              </button>
              <button
                type="button"
                className="btn btn--ghost"
                onClick={handleClearImage}
                disabled={isImporting}
              >
                <Trash2 size={15} aria-hidden="true" />
                Quitar imagen
              </button>
            </div>
          </section>
        </div>
      )}
    </div>
  );
}
