# Contexto activo

## Estado

- **Fase 1.1 implementada (Verificado en código y pruebas):** flujo Imagen → Procesamiento → Bastidor sin ruta antigua de preparación; procesamiento en Rust con fondo exterior, selección de regiones interiores, máscara editable (goma/restauración), historial por deltas, deshacer/rehacer, zoom/pan y comparación; paleta y preview cuantizada fieles a los colores reales.
- **Preview:** protocolo local en memoria (`stitch://`, en Windows `http://stitch.localhost`) con PNG de lado mayor ≤ 1024 px; interpolación triangular sin cuantización y vecino más cercano con cuantización. El frontend no recibe buffers ni rutas.
- **Estado del proyecto:** en memoria (Zustand, no persistido); máscara e historial viven en `ImageStore` de Rust durante la sesión; solo favoritos de bastidores se persisten en `localStorage`.
- **Impeccable:** `PRODUCT.md`, `DESIGN.md` y brief de superficie actualizados a la Fase 1.1; detector a ejecutar sobre los archivos tocados al cierre.

## Validación ejecutada

- `cargo test --lib`: 68 pruebas superadas (motor, máscara, historial, logotipos O/A/B/R, cuantización y preview).
- `cargo fmt --check`: correcto.
- `cargo clippy --all-targets`: sin advertencias.
- `npm test`: 44 pruebas superadas en 11 archivos (incluye visor, coordenadas de zoom/pan, store de ediciones y flujo).
- `npm run typecheck`, `npm run build`: correctos.

## Pendiente / siguiente paso

- Verificación de arranque con `npm run tauri dev` y recorrido interactivo completo con imagen real (importar → procesar → bastidor) y `npm run tauri build`; no es posible inspeccionar visualmente la ventana desde este entorno.
- Confirmar pendientes de `DATA/DATA.md`: orientación EXIF/perfiles de color, umbral de limpieza de componentes tras vectorizar, muestras PES y validación física de exportación futura.
- Fuera de alcance hasta fases posteriores: vectorización, contornos vectoriales editables, puntadas, simulación, PES y persistencia de proyectos (incluida la máscara).
