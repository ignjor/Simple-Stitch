# Contexto activo

## Estado

- **Fase 1.2 + operaciones avanzadas de color implementadas (Verificado en código y pruebas):** flujo Imagen → Procesamiento → Bastidor; procesamiento en Rust con fondo exterior, selección de regiones interiores, máscara editable (goma/restauración), herramienta Lazo para eliminar varios colores exactos de la paleta o unir un color de origen en otro de destino únicamente dentro de la selección, historial cronológico compartido (deltas de máscara + operaciones semánticas de color atómicas), zoom/pan, comparación, paleta con `pixelCount` y preview cuantizada fieles a los colores reales; indicador indeterminado «Procesando imagen…» bajo el canvas.
- **Operaciones de color:** `ColorDeletionOperation { polygon, colors }` y `ColorMergeOperation { polygon, source, target }` se aplican tras la cuantización sobre `QuantizedBase` en orden cronológico (`ColorOperation`); geometría par-impar con límites incluidos, RGBA exacto sin tolerancia, aislamiento espacial, unión solo con origen/destino presentes exactamente en la paleta base, reaplicación al reprocesar, ausencia de coincidencias sin historial y recuento real de paleta (`collect_palette_stats`).
- **Panel Color:** modo Eliminar colores / Unir colores; selección múltiple por clic con contador y limpieza; roles Origen/Destino con intercambio; acciones «Eliminar colores en selección» y «Unir colores en selección»; el lazo se conserva tras cada operación.
- **Indicador de procesamiento:** `PreviewCompare` muestra `LoaderCircle` + «Procesando imagen…» en un contenedor `.preview-processing` con `min-height: 24px` y `prefers-reduced-motion`; se controla con `isProcessing` del store y descarta respuestas/errores obsoletos sin ocultar la solicitud vigente.
- **Preview:** protocolo local en memoria (`stitch://`, en Windows `http://stitch.localhost`) con PNG de lado mayor ≤ 1024 px; interpolación triangular sin cuantización y vecino más cercano con cuantización. El frontend no recibe buffers ni rutas.
- **Estado del proyecto:** en memoria (Zustand, no persistido); máscara, historial y base cuantizada cacheada viven en `ImageStore` de Rust durante la sesión; el estado temporal `ColorWorkspaceState` (modo, selección y lazo) vive en `ProcessingStepPage`; solo favoritos de bastidores se persisten en `localStorage`.
- **Impeccable:** `PRODUCT.md`, `DESIGN.md` y brief de superficie actualizados; detector ejecutado sobre los archivos visuales tocados sin hallazgos.

## Validación ejecutada

- `cargo test --lib`: 107 pruebas superadas (motor, máscara, historial compartido, eliminación múltiple, unión dirigida/inversa, logotipos O/A/B/R, cuantización, paleta, reprocesado y preview).
- `cargo fmt --check`: correcto.
- `cargo clippy --all-targets`: sin advertencias.
- `npm test`: 71 pruebas superadas en 14 archivos (identidad y selección de color, workspace/lazo, ColorPanel, visor e indicador, coordenadas de zoom/pan, store con operaciones e `isProcessing` y flujo).
- `npm run typecheck`, `npm run build`: correctos.
- `impeccable.cmd detect --json` sobre archivos visuales tocados: `[]` (sin hallazgos).

## Pendiente / siguiente paso

- Verificación interactiva real con `npm run tauri dev` y una imagen de logotipo (eliminación múltiple, unión con intercambio de dirección, undo/redo y aparición/ocultamiento del indicador) y `npm run tauri build`; no es posible inspeccionar visualmente la ventana desde este entorno.
- Confirmar pendientes de `DATA/DATA.md`: orientación EXIF/perfiles de color, umbral de limpieza de componentes tras vectorizar, muestras PES y validación física de exportación futura.
- Fuera de alcance hasta fases posteriores: vectorización, contornos vectoriales editables, puntadas, simulación, PES y persistencia de proyectos (incluidas máscara y operaciones de color).
