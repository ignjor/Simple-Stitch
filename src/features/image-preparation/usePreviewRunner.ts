import { useEffect, useRef } from "react";

import type { ImageProcessingSettings } from "../../types/image";
import { useProjectStore } from "../../stores/projectStore";

const PREVIEW_DEBOUNCE_MS = 220;

/**
 * Dispara la regeneración de la vista previa cuando cambian los ajustes.
 *
 * El primer procesado al entrar en el editor es inmediato; los cambios
 * posteriores se agrupan con un debounce corto para no encadenar peticiones
 * por cada movimiento de un slider. El orden de llegada se controla en el
 * store mediante `requestId`.
 */
export function usePreviewRunner(
  sourceId: string | null,
  settings: ImageProcessingSettings,
) {
  const runPreview = useProjectStore((state) => state.runPreview);
  const isFirstRun = useRef(true);

  useEffect(() => {
    if (!sourceId) return;

    const delay = isFirstRun.current ? 0 : PREVIEW_DEBOUNCE_MS;
    isFirstRun.current = false;

    const timer = window.setTimeout(() => {
      void runPreview();
    }, delay);

    return () => window.clearTimeout(timer);
  }, [sourceId, settings, runPreview]);
}
