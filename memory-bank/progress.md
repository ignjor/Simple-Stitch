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

## 2026-12-20 — Fase 1.2 (lazo y eliminación selectiva de color)

- Añadido `color_removal.rs`: operación semántica polígono + RGBA exacto, geometría par-impar con límites incluidos, eliminación exacta sobre resultado cuantizado y conteo de coincidencias considerando eliminaciones activas.
- `EditHistory` pasa a ser cronológico y compartido: operaciones de máscara por deltas y eliminaciones de color semánticas; undo/redo coherentes entre goma, restauración, regiones y color.
- Pipeline separado en `build_quantized_base` + `process_from_base`; `ImageStore` cachea la base cuantizada por ajustes/versión de máscara y reaplica las operaciones locales activas. Paleta final con `pixelCount` real por color; se retiran colores sin píxeles visibles.
- Nuevo comando `delete_color_in_selection`, DTO `RgbaColorDto`, `PaletteColorDto.pixelCount` y acción explícita en el panel Color; selección de muestra, referencia de color, recuentos y estados deshabilitados.
- Nueva herramienta Lazo en el visor: captura libre en frontend, polígono normalizado reutilizando `viewport.ts`, overlay SVG discreto, limpiar/sustituir selección, conservación tras eliminar color y sin invocar Rust por movimiento.
- Pruebas Rust de polígonos, límites, transparencia, colores parecidos, sin coincidencias, reaplicación, caché, historial cronológico y roundtrip PNG→preview; pruebas frontend de identidad de color, lógica del lazo, ColorPanel, visor y store.
- Documentación actualizada (`README.md`, `DATA/DATA.md`, `PRODUCT.md`, `DESIGN.md`, brief y memoria).

## 2026-12-21 — Operaciones avanzadas de color e indicador de procesamiento

- `ColorDeletionOperation` pasa a varios RGBA exactos y se añade `ColorMergeOperation` (origen → destino exacto) con `ColorOperation` cronológico; `apply_color_operations` y `count_new_color_operation` simulan las operaciones activas sobre la base sin clonarla y exigen origen/destino exactos en la paleta base para unir.
- `EditHistory` mantiene eliminación múltiple y unión como pasos atómicos (`HistoryStep::Color`); `ImageStore` expone `delete_colors_in_selection` y `merge_colors_in_selection`; se retira `delete_color_in_selection`.
- Panel Color con selector Eliminar colores / Unir colores, selección múltiple por clic con contador y limpieza, roles Origen/Destino con intercambio y acciones «Eliminar colores en selección» / «Unir colores en selección»; estado temporal `ColorWorkspaceState` en `colorSelection.ts` conservando el lazo.
- Indicador indeterminado «Procesando imagen…» con `LoaderCircle` debajo del canvas, espacio reservado (`min-height: 24px`) y `prefers-reduced-motion`; se elimina el texto «Procesando…» duplicado de la barra superior.
- Pruebas Rust y frontend ampliadas para eliminación múltiple, unión dirigida/inversa, paleta y recuentos, cronología con goma/restauración, reprocesado, selección/roles, acciones e indicador; módulos de prueba Rust grandes separados a `*_tests.rs`.
- Documentación actualizada (`README.md`, `DATA/DATA.md`, `PRODUCT.md`, `DESIGN.md`, brief de superficie y memoria).

## 2026-12-21 — Fase 1.4 (motor de vectorización y editor vectorial)

- Añadidas dependencias Rust `vtracer` 1.0.0, `visioncortex` 0.9.3 y `clipper2-rust` 2.0.4; `ImageStore` conserva el resultado procesado completo (`ProcessedResultSnapshot`) y su revisión para vectorizar sin reimportar ni usar preview.
- Nuevo módulo `src-tauri/src/vector/`: mapa de etiquetas exacto con política de alfa, `Frontend` categórico propio para VTracer (Cutout + Spline/Polygon/Pixel, colores exactos, sin optimizadores), documento tipado en milímetros con nodos/límites/contornos/regiones/componentes y límites compartidos, validación geométrica con Clipper2, comparación raster de ida y vuelta (IoU, cobertura, componentes, huecos), edición atómica con historial propio y `VectorStore` con control de revisión (`vector_stale`).
- Nuevos comandos Tauri `inspect_vector_input`, `vectorize_image`, `get_vector_document`, `apply_vector_edit`, `undo_vector_edit`, `redo_vector_edit`, `release_vector_document` y DTOs `models/vector_dto.rs`.
- Flujo ampliado a Imagen → Procesamiento → Bastidor → Vectorización con ruta `/nuevo-proyecto/vectorizacion`, paso en la barra de progreso, guardas y botón de continuación desde Bastidor.
- Nueva pantalla `src/features/vectorization/` con vista presentacional, visor SVG nativo (zoom/pan con `viewport.ts`, comparación raster/vector de la misma revisión con opacidad, escala en mm, selección, nodos y manijas con arrastre provisional), panel de propiedades/calidad y estilos con tokens existentes; dominio puro `domain/vectorDocument.ts`, store `stores/vectorStore.ts` y servicio `services/vectorService.ts`.
- Pruebas nuevas: 38 Rust (total 145) y 35 frontend (total 106 en 18 archivos); `cargo fmt --check`, `cargo clippy --all-targets`, `npm run typecheck` y `npm run build` correctos; detector de Impeccable sobre `src/features/vectorization` con 0 anti-patrones tras corregir dos avisos de tokens.
- Documentación actualizada (`README.md`, `DATA/DATA.md`, `PRODUCT.md`, `DESIGN.md`, brief de superficie y memoria). Pendiente: recorrido interactivo real en la ventana nativa y `npm run tauri build`.
