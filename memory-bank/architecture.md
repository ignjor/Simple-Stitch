# Arquitectura

## Capas

- **UI (React + TypeScript):** `src/App.tsx` (rutas), `src/components/AppShell.tsx`, features en `src/features/{home,new-project,image-import,hoop-selection,image-preparation}`.
- **Estado:** `src/stores/projectStore.ts` (flujo, ajustes, preview, errores, `requestId`/`activeRequestId`); `src/stores/hoopFavoritesStore.ts` (favoritos persistidos en `localStorage`).
- **Servicios:** `src/services/imageService.ts` (invoke tipado), `fileDialogService.ts` (diálogo nativo), `previewUrl.ts` (URLs del protocolo local).
- **Puente Tauri:** comandos `inspect_image`, `process_image`, `sample_image_color`, `release_image` en `src-tauri/src/commands/image_commands.rs`; protocolo `stitch` en `commands/preview_protocol.rs`; DTOs en `models/`.
- **Motor Rust:** `src-tauri/src/image_processing/` — `decode`, `background`, `color`, `adjustments`, `noise`, `edges`, `quantize`, `preview`, `pipeline`, `session`; sin dependencia de Tauri salvo `session` como almacén en memoria.

## Datos y contratos

- `ImageProcessingSettings` (`camelCase`): `background { enabled, sampleColor, tolerance }`, `colorReduction { enabled, maxColors, dithering }`, `adjustments { brightness, contrast, saturation, sharpness }`, `noiseReduction` (`off|low|medium|high`). Validado en `pipeline::validate`.
- `ImageStore` guarda `original: Arc<RgbaImage>`, preview original y preview resultado; rechaza actualizaciones con `requestId` anterior.
- Preview URL: `/preview/{sourceId}/{original|result}?v={revision}`; solo memoria, `Cache-Control: no-store`.
- Errores: `CommandErrorDto { code, message }`; el frontend normaliza con `toUiError`.

## Decisiones clave

- Original inmutable; todas las operaciones parten de una copia derivada.
- Sin paso de selección de máquina; compatibilidad como metadato en `src/domain/hoops.ts`.
- Sin DPI físico asumido; el encaje usa solo proporción en píxeles.
- Librerías: `image` (sin features extra), `libimgquant` sin `threads` (evita rayon), `thiserror`; sin `palette`, `fast_image_resize`, `tracing` ni VTracer/Clipper2/rayon en esta fase.
