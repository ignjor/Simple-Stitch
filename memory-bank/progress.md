# Progreso

## 2026-12-20 — Fase 1

- Inicializada la memoria del proyecto.
- Reestructurado el frontend sobre el sistema visual existente: shell, Inicio, flujo de nuevo proyecto (Imagen → Bastidor → Preparación), catálogo con favoritos persistentes y editor de imagen con comparador.
- Implementado el motor Rust de imagen con pipeline determinista y 41 pruebas unitarias.
- Añadidas 30 pruebas de frontend con Vitest y scripts `test`/`typecheck`.
- Documentados `PRODUCT.md`, `DESIGN.md`, `.impeccable/design.json`, brief de superficie y `README.md`.
- Detectados y corregidos hallazgos de Impeccable en páginas renderizadas (contraste, tamaño de texto, pasos deshabilitados, mosaico de icono).
- `npm run tauri dev` verificó el arranque de la ventana nativa `Simple Stitch` (respondiendo) y se cerró de forma controlada.
- Pendiente: recorrido interactivo completo con imagen real y build de instalador.

## 2026-12-20 — Fase 1.1 (procesamiento de imagen)

- Reordenado el flujo a Imagen → Procesamiento → Bastidor; renombrados ruta, feature, componentes y textos, sin mantener la ruta antigua.
- Añadidos `mask.rs` (máscara editable y selección de región por semilla/tolerancia sobre la imagen base visible) y `edits.rs` (rasterización de trazos e historial por deltas con deshacer/rehacer).
- Nuevos comandos Tauri asíncronos `select_region`, `apply_edit_stroke`, `undo_edit`, `redo_edit` y DTOs `EditResultDto`/`NormalizedPointDto`; `ImageStore` conserva máscara e historial por imagen con `Arc` y copia al escribir solo si hay instantáneas simultáneas.
- Pipeline actualizado: fondo exterior → máscara → ajustes → cuantización → preview; la paleta expuesta corresponde a los colores reales del resultado y la preview cuantizada usa vecino más cercano (sin colores interpolados).
- Visor reescrito sobre canvas con zoom/pan, controles visibles, indicador de porcentaje, pincel escalado, trazos provisionales agrupados por gesto y coordenadas normalizadas; `utils/viewport.ts` con pruebas deterministas.
- Añadidas pruebas Rust de logotipos O/A/B/R, fondos de color, tolerancias, goma/restauración exactas, historial, transparencia y preview sin colores ajenos; pruebas frontend de visor, coordenadas, store y flujo.
- Documentación actualizada (`README.md`, `DATA/DATA.md`, `PRODUCT.md`, `DESIGN.md`, brief de superficie y memoria).
