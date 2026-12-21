# Contexto activo

## Estado

- **Fase 1.2 implementada (Verificado en código y pruebas):** flujo Imagen → Procesamiento → Bastidor; procesamiento en Rust con fondo exterior, selección de regiones interiores, máscara editable (goma/restauración), herramienta Lazo para eliminar un color exacto de la paleta únicamente dentro de la selección, historial cronológico compartido (deltas de máscara + operaciones semánticas de color), zoom/pan y comparación; paleta con `pixelCount` y preview cuantizada fieles a los colores reales.
- **Eliminación de color:** `ColorDeletionOperation { polygon, color }` se aplica tras la cuantización sobre `QuantizedBase`; geometría par-impar con límites incluidos, RGBA exacto sin tolerancia, aislamiento espacial, reaplicación al reprocesar con colores exactos coincidentes y recuento real de paleta (`collect_palette_stats`).
- **Preview:** protocolo local en memoria (`stitch://`, en Windows `http://stitch.localhost`) con PNG de lado mayor ≤ 1024 px; interpolación triangular sin cuantización y vecino más cercano con cuantización. El frontend no recibe buffers ni rutas.
- **Estado del proyecto:** en memoria (Zustand, no persistido); máscara, historial y base cuantizada cacheada viven en `ImageStore` de Rust durante la sesión; la selección del lazo es temporal; solo favoritos de bastidores se persisten en `localStorage`.
- **Impeccable:** `PRODUCT.md`, `DESIGN.md` y brief de superficie actualizados a la Fase 1.2; detector a ejecutar sobre archivos tocados al cierre.

## Validación ejecutada

- `cargo test --lib`: 91 pruebas superadas (motor, máscara, historial compartido, eliminación por lazo, logotipos O/A/B/R, cuantización, paleta y preview).
- `cargo fmt --check`: correcto.
- `cargo clippy --all-targets`: sin advertencias.
- `npm test`: 59 pruebas superadas en 14 archivos (incluye identidad de color, lazo, ColorPanel, visor, coordenadas de zoom/pan, store de ediciones y flujo).
- `npm run typecheck`, `npm run build`: correctos.

## Pendiente / siguiente paso

- Verificación de arranque con `npm run tauri dev` y recorrido interactivo completo con imagen real (importar → procesar → lazo → eliminar color → bastidor) y `npm run tauri build`; no es posible inspeccionar visualmente la ventana desde este entorno.
- Confirmar pendientes de `DATA/DATA.md`: orientación EXIF/perfiles de color, umbral de limpieza de componentes tras vectorizar, muestras PES y validación física de exportación futura.
- Fuera de alcance hasta fases posteriores: vectorización, contornos vectoriales editables, puntadas, simulación, PES y persistencia de proyectos (incluidas máscara y operaciones de color).
