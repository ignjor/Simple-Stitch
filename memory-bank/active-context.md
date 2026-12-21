# Contexto activo

## Estado

- **Fase 1.4 implementada (Verificado en código y pruebas):** flujo Imagen → Procesamiento → Bastidor → Vectorización. El procesamiento en Rust (fondo exterior, regiones, goma/restauración, lazo de color, cuantización, paleta con recuentos) se conserva íntegro y `ImageStore` guarda además el resultado final a resolución completa (`ProcessedResultSnapshot`: imagen, paleta, cuantización activa, transparencia, dimensiones) para vectorizar sin reimportar ni usar la preview.
- **Motor de vectorización (`src-tauri/src/vector/`):** mapa de etiquetas exacto por RGB (`label_map.rs`), `Frontend` categórico propio para VTracer 1.0 (`exact_frontend.rs`), pipeline Cutout + Spline/Polygon/Pixel con `color_precision = 8`, `layer_difference = 0`, `filter_speckle = 0`, sin paleta automática ni optimizadores, fitters sustituidos por `Identity`; conversión de la salida a documento propio (`build.rs`) con nodos únicos, límites con identidad/usos y límites compartidos; validación/geometría con Clipper2 (`geometry.rs`, `document.rs`); comparación raster de ida y vuelta por barrido `nonzero` (`raster_compare.rs`); edición atómica con historial propio (`edit.rs`); almacén con control de revisión y descarte de peticiones obsoletas (`store.rs`, `vectorize.rs`).
- **Documento vectorial:** `VectorDocument` esquema v1 en milímetros del diseño (transformación píxel→mm con escala del diseño elegido y posición centrada en bastidor, tolerancia de aplanado `min(0,05 mm, 0,25 px)`), paleta, regiones, componentes con contornos exteriores/huecos, nodos esquina/curva suave, límites compartidos, estadísticas, advertencias y validación raster (IoU/cobertura/píxeles distintos/componentes/huecos). Umbral de alfa 1–255 (128 por defecto) solo para inclusión geométrica; transparencia nunca es color.
- **Comandos Tauri nuevos:** `inspect_vector_input`, `vectorize_image`, `get_vector_document`, `apply_vector_edit`, `undo_vector_edit`, `redo_vector_edit`, `release_vector_document` (DTOs en `models/vector_dto.rs`). `VectorStore` gestiona documento autoritativo por origen, historial vectorial y `vector_stale` cuando la revisión raster difiere.
- **Frontend:** `types/vector.ts`, `services/vectorService.ts`, `domain/vectorDocument.ts` (rutas `d` desde límites, inversión de cúbicos, geometría provisional, mapeo escenario↔mm), `stores/vectorStore.ts` (peticiones con `requestId`, bloqueo de edición si está obsoleto o cambió la firma diseño/bastidor, selección y edición), `features/vectorization/` (`VectorizationStepPage` contenedor, `VectorizationView` presentacional, `VectorStage` SVG nativo con zoom/pan/comparación/selección/arrastre provisional, `VectorEditorOverlay`, `VectorPanel`, `vectorization.css`), paso nuevo en `steps.ts`, ruta `/nuevo-proyecto/vectorizacion`, guardas en `NewProjectLayout` y botón «Continuar a vectorización» en `HoopStepPage`.
- **Estado y persistencia:** todo en memoria de la sesión (Zustand + `ImageStore` + `VectorStore`); solo favoritos de bastidores en `localStorage`. El documento vectorial no se persiste ni se exporta.
- **Impeccable:** `PRODUCT.md`, `DESIGN.md`, `.impeccable/surfaces/new-project-flow.md` y README actualizados; detector sobre `src/features/vectorization`: 0 anti-patrones (dos avisos de tokens corregidos: `var(--accent)` y `var(--r-pill)`).

## Validación ejecutada

- `cargo test --lib`: **145 pruebas superadas** (107 previas + 38 de vectorización: label map, geometría/Clipper2, VTracer Pixel/Spline, límites compartidos, huecos, islas, alpha, edición, historial, almacén).
- `cargo fmt --check`: correcto.
- `cargo clippy --all-targets`: sin advertencias.
- `npm test`: **106 pruebas superadas** en 18 archivos (dominio vectorial, store de vectorización, visor SVG, vista de vectorización y flujo de 4 pasos, además de las 71 previas).
- `npm run typecheck`, `npm run build`: correctos.
- `impeccable.cmd detect src/features/vectorization`: 0 anti-patrones (sin reglas de página parseada en CLI estático).

## Pendiente / siguiente paso

- Validación interactiva real con `npm run tauri dev` sobre logotipos reales (importar → procesar → bastidor → vectorizar → comparar → editar nodos → eliminar componente → undo/redo → volver a Procesamiento y comprobar obsolescencia → re-vectorizar) y `npm run tauri build`; no es posible inspeccionar visualmente la ventana desde este entorno.
- Ajuste de `corner_threshold`, `length_threshold`, `splice_threshold` y `simplify` con logotipos representativos; validar físicamente el umbral de 0,8 mm² antes de convertirlo en regla de digitalización.
- Pendientes de `DATA/DATA.md`: orientación EXIF/perfiles de color, política de cancelación de vectorización, persistencia del documento vectorial con el proyecto, muestras PES y validación física de exportación futura.
- Fuera de alcance hasta fases posteriores: digitalización de puntadas (Tatami/Satin/underlay/pull compensation), simulación, PES y edición vectorial avanzada (booleanas, simplificación manual, reparación guiada).
