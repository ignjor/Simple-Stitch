# Contexto activo

## Estado

- **Fase 1 implementada (Verificado en código y pruebas):** ventana de inicio, flujo de nuevo proyecto en una ventana (importar → bastidor → preparación), catálogo de áreas con favoritos persistentes sin paso de máquina, y preparación real en Rust (fondo por flood fill, tono, ruido, bordes, cuantización, preview y comparación).
- **Preview:** protocolo local en memoria (`stitch://`, en Windows `http://stitch.localhost`) con PNG de lado mayor ≤ 1024 px; el frontend no recibe buffers ni rutas.
- **Estado del proyecto:** en memoria (Zustand, no persistido); solo favoritos de bastidores se persisten en `localStorage`.
- **Impeccable:** `PRODUCT.md`, `DESIGN.md`, `.impeccable/design.json` y brief de superficie documentados; detector ejecutado sobre `src` y páginas Inicio/Importación renderizadas sin hallazgos tras correcciones.

## Validación ejecutada

- `cargo test --lib`: 41 pasadas.
- `cargo fmt --check`: correcto.
- `cargo clippy --all-targets`: sin advertencias.
- `npm test`: 30 pasadas (10 archivos).
- `npm run typecheck`, `npm run build`: correctos.

## Pendiente / siguiente paso

- `npm run tauri dev` arrancó la ventana nativa `Simple Stitch` respondiendo y se cerró de forma controlada; falta el recorrido interactivo completo con una imagen real y `npm run tauri build`.
- Confirmar pendientes de `DATA/DATA.md`: orientación EXIF/perfiles de color, umbral de limpieza de componentes tras vectorizar, muestras PES y validación física de exportación futura.
- Fuera de alcance hasta fases posteriores: vectorización, contornos editables, puntadas, simulación, PES y persistencia de proyectos.
