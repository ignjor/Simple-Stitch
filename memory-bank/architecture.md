# Arquitectura

## Capas

- **UI (React + TypeScript):** `src/App.tsx` (rutas Imagen → Procesamiento → Bastidor), `src/components/AppShell.tsx`, features en `src/features/{home,new-project,image-import,image-processing,hoop-selection}`.
- **Visor:** `src/features/image-processing/PreviewCompare.tsx` (canvas de resultado, original superpuesta, trazos provisionales, zoom/pan y herramientas) + `src/utils/viewport.ts` (matemática pura de encaje, zoom anclado, pan y mapeo a coordenadas normalizadas).
- **Estado:** `src/stores/projectStore.ts` (flujo, ajustes, preview, errores, `canUndo`/`canRedo`, cola de ediciones, `requestId`/`activeRequestId`); `src/stores/hoopFavoritesStore.ts` (favoritos persistidos en `localStorage`).
- **Servicios:** `src/services/imageService.ts` (invoke tipado), `fileDialogService.ts` (diálogo nativo), `previewUrl.ts` (URLs del protocolo local).
- **Puente Tauri:** comandos asíncronos `inspect_image`, `process_image`, `sample_image_color`, `select_region`, `apply_edit_stroke`, `undo_edit`, `redo_edit`, `release_image` en `src-tauri/src/commands/image_commands.rs`; protocolo `stitch` en `commands/preview_protocol.rs`; DTOs en `models/`.
- **Motor Rust:** `src-tauri/src/image_processing/` — `decode`, `background`, `color`, `mask`, `edits`, `adjustments`, `noise`, `edges`, `quantize`, `preview`, `pipeline`, `session`; sin dependencia de Tauri salvo `session` como almacén en memoria.

## Datos y contratos

- `ImageProcessingSettings` (`camelCase`): `background { enabled, sampleColor, tolerance }`, `colorReduction { enabled, maxColors, dithering }`, `adjustments { brightness, contrast, saturation, sharpness }`, `noiseReduction` (`off|low|medium|high`). Validado en `pipeline::validate`. `background.tolerance` se comparte entre fondo exterior y selección de región.
- `ImageStore` guarda por origen `original: Arc<RgbaImage>`, `mask: Arc<CorrectionMask>`, `history: EditHistory`, preview original y preview resultado; rechaza actualizaciones con `requestId` anterior.
- `CorrectionMask` (resolución completa): `EDIT_NONE`, `EDIT_ERASE`, `EDIT_RESTORE`. `EditHistory` guarda operaciones con deltas `PixelChange { index, before, after }` y un cursor de deshacer/rehacer.
- Selección de región: flood fill 4-conexo por semilla sobre `prepare_base_image` (fondo exterior + máscara aplicados), color de semilla y `background.tolerance`; alfa 0 no participa ni sirve de puente.
- Trazos: puntos normalizados 0..1 agrupados por gesto; `brushSize` en píxeles originales (1..=256 motor); rasterización determinista segmento-punto.
- Preview URL: `/preview/{sourceId}/{original|result}?v={revision}`; solo memoria, `Cache-Control: no-store`. Con cuantización el PNG se reduce con vecino más cercano y el canvas usa `image-rendering: pixelated`.
- Errores: `CommandErrorDto { code, message }`; el frontend normaliza con `toUiError`.

## Decisiones clave

- Original inmutable; todas las operaciones parten de una copia derivada y la máscara se aplica antes de los ajustes.
- Pipeline: original → fondo exterior → máscara → tono → ruido → bordes → cuantización → preview.
- Paleta y `colorCount` reflejan los colores visibles distintos realmente presentes en el resultado cuantizado; dithering desactivado por defecto.
- Zoom 100–800 % respecto al encuadre ajustado, solo visual; no modifica resolución ni dispara procesamiento. Pan con herramienta Mover o botón central; Ajustar resetea.
- Historial por deltas y cola ordenada de ediciones en el store; cada edición confirmada dispara una nueva preview con control de peticiones obsoletas.
- Sin paso de selección de máquina; compatibilidad como metadato en `src/domain/hoops.ts`.
- Sin DPI físico asumido; el encaje usa solo proporción en píxeles.
- Librerías: `image` (sin features extra), `libimgquant` sin `threads` (evita rayon), `thiserror`; sin `palette`, `fast_image_resize`, `tracing` ni VTracer/Clipper2/rayon en esta fase.
