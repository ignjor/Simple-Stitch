# Arquitectura

## Capas

- **UI (React + TypeScript):** `src/App.tsx` (rutas Imagen → Procesamiento → Bastidor), `src/components/AppShell.tsx`, features en `src/features/{home,new-project,image-import,image-processing,hoop-selection}`.
- **Visor:** `src/features/image-processing/PreviewCompare.tsx` (canvas de resultado, original superpuesta, trazos provisionales, captura y superposición del lazo, zoom/pan y herramientas) + `src/utils/viewport.ts` (matemática pura de encaje, zoom anclado, pan y mapeo a coordenadas normalizadas) + `src/utils/lasso.ts` (geometría pura del lazo).
- **Estado:** `src/stores/projectStore.ts` (flujo, ajustes, preview, errores, `canUndo`/`canRedo`, cola de ediciones, `requestId`/`activeRequestId`); `src/stores/hoopFavoritesStore.ts` (favoritos persistidos en `localStorage`). La selección de lazo y el color seleccionado son estado temporal de `ProcessingStepPage`; `src/domain/colorSelection.ts` centraliza la identidad RGBA exacta y la habilitación de la acción.
- **Servicios:** `src/services/imageService.ts` (invoke tipado), `fileDialogService.ts` (diálogo nativo), `previewUrl.ts` (URLs del protocolo local).
- **Puente Tauri:** comandos asíncronos `inspect_image`, `process_image`, `sample_image_color`, `select_region`, `apply_edit_stroke`, `delete_color_in_selection`, `undo_edit`, `redo_edit`, `release_image` en `src-tauri/src/commands/image_commands.rs`; protocolo `stitch` en `commands/preview_protocol.rs`; DTOs en `models/` (incluido `RgbaColorDto` y `PaletteColorDto.pixelCount`).
- **Motor Rust:** `src-tauri/src/image_processing/` — `decode`, `background`, `color`, `mask`, `color_removal`, `edits`, `adjustments`, `noise`, `edges`, `quantize`, `preview`, `pipeline`, `session`; sin dependencia de Tauri salvo `session` como almacén en memoria.

## Datos y contratos

- `ImageProcessingSettings` (`camelCase`): `background { enabled, sampleColor, tolerance }`, `colorReduction { enabled, maxColors, dithering }`, `adjustments { brightness, contrast, saturation, sharpness }`, `noiseReduction` (`off|low|medium|high`). Validado en `pipeline::validate`. `background.tolerance` se comparte entre fondo exterior y selección de región.
- `ImageStore` guarda por origen `original: Arc<RgbaImage>`, `mask: Arc<CorrectionMask>`, `mask_revision`, `history: EditHistory`, `base_cache` (base cuantizada + ajustes + versión de máscara), preview original y preview resultado; rechaza actualizaciones con `requestId` anterior.
- `CorrectionMask` (resolución completa): `EDIT_NONE`, `EDIT_ERASE`, `EDIT_RESTORE`. `EditHistory` guarda un enum cronológico `EditOperation`: `Mask { changes }` con deltas `PixelChange { index, before, after }` y `ColorDeletion(ColorDeletionOperation { polygon, color })` semántico, con cursor de deshacer/rehacer y `color_deletions()` activo.
- Selección de región: flood fill 4-conexo por semilla sobre `prepare_base_image` (fondo exterior + máscara aplicados), color de semilla y `background.tolerance`; alfa 0 no participa ni sirve de puente.
- Trazos: puntos normalizados 0..1 agrupados por gesto; `brushSize` en píxeles originales (1..=256 motor); rasterización determinista segmento-punto.
- Eliminación de color por lazo: `ColorDeletionOperation` con polígono normalizado y RGBA exacto. `color_removal.rs` valida (≥3 puntos, color visible), recorre el bbox del polígono con regla par-impar y límites incluidos, elimina solo píxeles visibles con RGBA idéntico y cuenta coincidencias teniendo en cuenta operaciones activas sin clonar la base.
- `QuantizedBase` separa el resultado cuantizado base de las eliminaciones locales. `process_from_base` clona la base, aplica las operaciones activas si la cuantización está activa y `collect_palette_stats` recalcula paleta visible y `pixelCount` en orden estable. La caché se invalida al cambiar ajustes o la versión de máscara; las eliminaciones de color no invalidan la base.
- Preview URL: `/preview/{sourceId}/{original|result}?v={revision}`; solo memoria, `Cache-Control: no-store`. Con cuantización el PNG se reduce con vecino más cercano y el canvas usa `image-rendering: pixelated`.
- Errores: `CommandErrorDto { code, message }`; el frontend normaliza con `toUiError`.

## Decisiones clave

- Original inmutable; todas las operaciones parten de una copia derivada y la máscara se aplica antes de los ajustes.
- Pipeline: original → fondo exterior → máscara → tono → ruido → bordes → cuantización (base) → eliminaciones locales de color por lazo → recuento de paleta y preview.
- Paleta y `colorCount` reflejan los colores visibles distintos realmente presentes en el resultado final cuantizado, con `pixelCount` por color; dithering desactivado por defecto. Las operaciones de color solo se aplican con reducción de colores activa y se conservan semánticamente para reaplicarse si el color exacto vuelve a producirse.
- Zoom 100–800 % respecto al encuadre ajustado, solo visual; no modifica resolución ni dispara procesamiento. Pan con herramienta Mover o botón central; Ajustar resetea.
- Historial cronológico compartido y cola ordenada de ediciones en el store; cada edición confirmada (con cambios) dispara una nueva preview con control de peticiones obsoletas. La eliminación de color sin coincidencias devuelve 0, no registra historial y no relanza preview.
- Sin paso de selección de máquina; compatibilidad como metadato en `src/domain/hoops.ts`.
- Sin DPI físico asumido; el encaje usa solo proporción en píxeles.
- Librerías: `image` (sin features extra), `libimgquant` sin `threads` (evita rayon), `thiserror`; sin `palette`, `fast_image_resize`, `tracing` ni VTracer/Clipper2/rayon en esta fase.
