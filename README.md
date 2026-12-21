<p align="center">
  <picture>
    <img alt="Logo de la app" src="public/favicon.ico" width="70">
  </picture>
</p>

# Simple Stitch 


Aplicación de escritorio local para Windows 10/11 que prepara imágenes destinadas a bordado en máquinas Brother. Esta entrega cubre la ventana de inicio, la creación de un proyecto mediante importación de imagen, el procesamiento no destructivo de la imagen (incluida la eliminación múltiple y la unión de colores con lazo), la selección de un área de bastidor con favoritos persistentes y la **vectorización** del resultado procesado en un documento editable por regiones, componentes y nodos.

El objetivo es un sistema con funciones profesionales y potentes, sin dejar de ser simple y facil de usar para cualquier persona. 

> **Fuente de verdad del producto y la arquitectura:** [`DATA/DATA.md`](DATA/DATA.md). Este README describe exactamente lo implementado en la Fase 1.4 y distingue lo planificado.

## Estado actual

### Implementado (Fase 1.4)

- Ventana Tauri 2 de una sola ventana con shell propio (sidebar Simple Stitch, Inicio y Nuevo proyecto).
- Rutas internas con React Router (`HashRouter`): `/`, `/nuevo-proyecto/imagen`, `/nuevo-proyecto/procesamiento`, `/nuevo-proyecto/bastidor`, `/nuevo-proyecto/vectorizacion`. La antigua ruta de preparación no existe.
- Importación mediante diálogo nativo de Tauri: PNG, JPG/JPEG y WebP estático; validación de extensión, formato real por contenido, tamaño, dimensiones y decodificación en Rust.
- Metadatos de la imagen: nombre, tipo detectado, dimensiones en píxeles, tamaño y detección de canal alfa/transparencia.
- Procesamiento real en Rust sobre una copia derivada con original inmutable:
  - fondo exterior por flood fill 4-conexo desde bordes;
  - selección de regiones interiores (O, A, B, R…) por semilla y tolerancia, acumulable y con historial;
  - goma y restauración sobre una máscara editable a resolución completa;
  - herramienta Lazo para encerrar zonas libres, eliminar varios colores exactos de la paleta o unir un color de origen en otro de destino únicamente dentro de la selección;
  - deshacer y rehacer compartido y cronológico para máscara y operaciones de color (eliminación múltiple y unión), con deltas/operaciones semánticas compactas y un único paso atómico por acción;
  - brillo/contraste/saturación, reducción de ruido, definición de bordes y cuantización;
  - paleta con recuento real de píxeles por color y vista previa fiel a la paleta cuando hay cuantización (sin colores interpolados).
- Indicador visible «Procesando imagen…» con icono `LoaderCircle` debajo del canvas del visor, con espacio reservado para evitar saltos y respeto a `prefers-reduced-motion`; sigue el estado real de la solicitud vigente (`isProcessing` del store y `usePreviewRunner`).
- Visor con zoom (rueda y controles, anclado al cursor), pan, ajuste a ventana, indicador de porcentaje, pincel escalado a coordenadas reales y contorno/relleno discreto de la selección de lazo.
- Comparación sincronizada original/resultado (divisor deslizable, asa arrastrable, alternancia rápida y tablero de transparencia).
- Catálogo de áreas de bastidor con compatibilidad documentada/no confirmada como metadato, sin paso de selección de máquina.
- Favoritos persistentes en `localStorage`, siempre mostrados primero; el resto conserva orden estable.
- Colocación inicial proporcional y centrada dentro del área útil; edición de ancho o alto final conservando proporción; aviso si el diseño supera el área.
- Notificaciones Sonner para importación, muestreo y avisos; errores de procesamiento inline con reintento.
- **Vectorización (Fase 1.4):**
  - nueva etapa `/nuevo-proyecto/vectorizacion`, disponible tras elegir bastidor y dimensiones finales, sin volver a importar la imagen ni generar archivos intermedios;
  - motor Rust propio que toma el resultado final en memoria de `ImageStore` a resolución completa (fondo exterior, máscara, ajustes, ruido, bordes, cuantización y operaciones de color por lazo) y construye un mapa de etiquetas exacto por color con política explícita de alfa;
  - integración de `vtracer` 1.0 como biblioteca (Cutout sin costuras + Spline, paleta automática desactivada, `color_precision = 8`, `layer_difference = 0`, `filter_speckle = 0`) mediante un `Frontend` categórico propio que alimenta el label map exacto sin reclustering ni cuantización adicional;
  - documento vectorial tipado y versionado en milímetros del diseño: paleta, regiones por color, componentes conectados, contornos exteriores y huecos, nodos de anclaje, límites con identidad propia (los límites compartidos los referencian ambas regiones en sentidos opuestos) y transformación explícita píxel → mm con posición dentro del bastidor;
  - validación topológica con `clipper2-rust` 2.0.4 (unidades enteras a 1.000.000/mm, unión para detectar autointersecciones, áreas firmadas, contención de huecos) y comparación de ida y vuelta re-rasterizando el documento a la resolución original (IoU y cobertura por color, píxeles distintos, componentes y huecos esperados frente a vectoriales);
  - editor SVG nativo con zoom/pan, ajuste a ventana, escala en milímetros, comparación raster/vector (solo raster, solo vector o superpuesto con opacidad), selección de regiones y componentes, reasignación de color de la paleta sin tocar geometría, eliminación manual de componentes, edición de nodos y manijas Bézier con previsualización provisional y confirmación atómica, conversión esquina ↔ curva suave, deshacer/rehacer propio del documento y detección de documentos obsoletos cuando cambia el raster o el diseño;
  - advertencias de calidad (componentes pequeños por debajo de 0,8 mm² sin eliminación automática, problemas topológicos, transparencia parcial y desviación raster) con estadísticas reales por color, región y componente.
- Pruebas unitarias de Rust y de frontend, y documentación del sistema visual con Impeccable.

### Planificado (no implementado)

- Digitalización de puntadas (Tatami, Satin, underlay, pull compensation, secuenciación), simulación de bordado y exportación PES 4.0.
- Operaciones booleanas de edición avanzada, simplificación manual de regiones y reparación geométrica guiada (la validación ya detecta los problemas y los límites compartidos se editan de forma coherente).
- Persistencia de proyectos (incluida la máscara, las operaciones de color y el documento vectorial) y sección de proyectos recientes (hoy es un empty state honesto).
- Segmentación semántica de fondos complejos (fotografías, cabello).

## Stack técnico

| Capa | Tecnología |
|---|---|
| Escritorio | Tauri 2 (ventana nativa, diálogo, protocolo local de vistas previas) |
| Frontend | React 19 + TypeScript 6 + Vite 8 |
| Navegación | `react-router` 8 (`HashRouter`, una sola ventana) |
| Estado UI | Zustand 5 (estado de flujo + persistencia de favoritos) |
| Notificaciones | Sonner 2 (un único `Toaster` global) |
| Iconos | Lucide React |
| Diálogo de archivos | `@tauri-apps/plugin-dialog` |
| Motor | Rust (edition 2024), `image` 0.25, `libimgquant` 3.0, `vtracer` 1.0, `visioncortex` 0.9.3, `clipper2-rust` 2.0.4, `thiserror` 2 |
| Pruebas | `cargo test` (Rust) + Vitest (frontend) |

## Requisitos de entorno (Windows)

- Windows 10/11 con WebView2 Runtime.
- Node.js 22 y npm 10 (probado con Node 22.22.3 / npm 10.9.8).
- Rust estable con `cargo` y `rustc` 1.88 o superior (probado con 1.100.1). `image` declara MSRV 1.88 y `libimgquant` 1.85.
- Microsoft C++ Build Tools / Visual Studio Build Tools con el workload de C++ (requisito de Tauri en Windows).
- Tauri CLI instalado como dependencia de desarrollo (`@tauri-apps/cli`).

## Instalación y comandos

```powershell
npm install            # dependencias frontend
npm run tauri dev      # desarrollo: Vite + ventana nativa Tauri
npm run tauri build    # compilación de la aplicación
npm run dev            # solo Vite (http://localhost:1420)
npm run build          # tsc + vite build
npm run typecheck      # tsc --noEmit
npm test               # Vitest (pruebas de frontend)

cd src-tauri
cargo test             # pruebas unitarias del motor Rust
cargo fmt --check      # formato Rust
cargo clippy --all-targets
```

## Arquitectura

```mermaid
flowchart TD
    UI[React UI<br/>pages + features] --> STORE[Zustand stores<br/>projectStore / vectorStore / hoopFavoritesStore]
    UI --> ROUTER[React Router<br/>HashRouter]
    STORE --> SERVICES[Frontend services<br/>imageService / vectorService / fileDialogService / previewUrl]
    UI --> DIALOG[Tauri Dialog plugin<br/>selector nativo]
    SERVICES --> IPC[Tauri invoke]
    IPC --> COMMANDS[Tauri commands<br/>imagen + vectorización y edición vectorial]
    COMMANDS --> CORE[Rust image_processing<br/>módulos puros]
    CORE --> LIBS[image + libimgquant]
    CORE --> STOREIMG[ImageStore en memoria<br/>original + máscara + historial + resultado final a resolución completa + previews PNG]
    COMMANDS --> VECTOR[Rust vector<br/>label map + VTracer + documento tipado + Clipper2]
    VECTOR --> VLIBS[vtracer 1.0 + visioncortex + clipper2-rust]
    VECTOR --> STOREVEC[VectorStore en memoria<br/>documento vigente + historial vectorial + label map de origen]
    STOREIMG --> VECTOR
    STOREIMG --> PROTOCOL[Protocolo local stitch://<br/>previews en memoria]
    PROTOCOL --> UI
    COMMANDS --> DTOS[DTOs camelCase<br/>CommandErrorDto]
    DTOS --> IPC
```

La interfaz nunca recibe buffers de imagen ni rutas de archivos para previsualizar: Rust mantiene el original decodificado y las vistas previas PNG en memoria, y el WebView las solicita por un protocolo local restringido a `/preview/{sourceId}/{original|result}`.

### Responsabilidades del frontend

| Archivo | Responsabilidad |
|---|---|
| `src/main.tsx` | Montaje de React, `HashRouter`, único `Toaster` de Sonner e imports de los estilos base del sistema visual. |
| `src/App.tsx` | Definición de rutas de la SPA y guardas de navegación del flujo. |
| `src/components/AppShell.tsx` | Shell de aplicación: sidebar, navegación, estado del motor local, drawer en ventanas estrechas y `Outlet`. |
| `src/components/SliderField.tsx` | Slider accesible reutilizable (etiqueta, valor visible, `aria-valuetext`). |
| `src/features/home/HomePage.tsx` + `home.css` | Pantalla de inicio: acceso a nuevo proyecto, empty state honesto de proyectos recientes y explicación del alcance de la etapa. |
| `src/features/new-project/NewProjectLayout.tsx`, `steps.ts`, `new-project.css` | Flujo progresivo de cuatro pasos (Imagen → Procesamiento → Bastidor → Vectorización) sin paso de máquina; rutas habilitadas según estado (la vectorización exige bastidor y tamaño de diseño). |
| `src/features/vectorization/VectorizationStepPage.tsx` | Contenedor del paso Vectorización: conecta `projectStore`/`vectorStore`, aplica guardas, calcula obsolescencia por raster o diseño y delega las operaciones vectoriales en Rust. |
| `src/features/vectorization/VectorizationView.tsx` | Vista presentacional de la etapa: cabecera, avisos de obsolescencia/error, visor, modos de comparación, opacidad del raster, indicador «Vectorizando imagen…» y panel de entrada con umbral de alfa. |
| `src/features/vectorization/VectorStage.tsx` + `VectorEditorOverlay.tsx` | Visor SVG nativo: componentes desde límites tipados en mm, encuadre/zoom/pan con `viewport.ts`, superposición raster de la misma revisión, escala en milímetros, selección y arrastre provisional de nodos y controles Bézier con confirmación al soltar. |
| `src/features/vectorization/VectorPanel.tsx` | Panel de propiedades: paleta con reasignación y recuentos, datos de la región seleccionada, acción de eliminar componente, edición de tipo de nodo, estadísticas reales, comparación raster y advertencias. |
| `src/domain/vectorDocument.ts` | Dominio puro del documento vectorial: índices, construcción del atributo `d` desde límites y contornos, inversión de curvas compartidas, geometría provisional de nodos/manijas, descripción de componentes y mapeo escenario ↔ milímetros. |
| `src/stores/vectorStore.ts` | Estado no persistido de la vectorización: documento, obsolescencia, historial vectorial, selección, petición vigente y descarte de respuestas/errores obsoletos; bloquea ediciones si el raster o el diseño cambiaron. |
| `src/services/vectorService.ts`, `src/types/vector.ts` | Invocaciones tipadas a los comandos de vectorización/edición y contratos TypeScript del documento y sus operaciones. |
| `src/features/image-import/ImportStepPage.tsx` + `import.css` | Selección nativa, cancelación normal, estados de análisis/error, metadatos y vista previa del original. |
| `src/features/hoop-selection/HoopStepPage.tsx`, `HoopPreview.tsx`, `DimensionField.tsx`, `hoop.css` | Catálogo con favoritos, vista proporcional del área útil, ajuste ancho/alto con proporción y aviso de desbordamiento. |
| `src/features/image-processing/ProcessingStepPage.tsx` | Editor de procesamiento: cabecera, herramientas (Mover, Región, Lazo, Goma, Restaurar), tamaño de pincel, limpiar lazo, deshacer/rehacer, pestañas de ajustes, estado del panel Color (modo eliminar/unir, selección múltiple y lazo activo), acciones explícitas de eliminación y unión en selección, muestreo de color y acciones de reinicio. |
| `src/features/image-processing/PreviewCompare.tsx` | Visor en canvas: comparador original/resultado, divisor con asa, zoom/pan, coordenadas normalizadas, pincel visual, captura del lazo, trazos provisionales agrupados e indicador indeterminado de procesamiento bajo el canvas. |
| `src/features/image-processing/panels/ColorPanel.tsx` | Panel Color: cuantización, paleta con recuentos de píxeles por color, selector de modo (Eliminar colores / Unir colores), selección múltiple de muestras, contador y limpieza de selección, roles Origen/Destino con intercambio y acciones «Eliminar colores en selección» y «Unir colores en selección». |
| `src/features/image-processing/panels/{Background,Detail,Tone}Panel.tsx` | Paneles Fondo (exterior y selección de regiones), Tono y Detalle con controles reales conectados a los ajustes tipados. |
| `src/domain/colorSelection.ts` | Identidad RGBA exacta de color, búsqueda de la entrada vigente en la paleta, selección múltiple, selección ordenada origen/destino, intercambio, depuración tras actualizar la paleta, estado temporal del panel Color (modo, colores y lazo) y habilitación de las acciones de eliminación y unión. |
| `src/utils/lasso.ts` | Geometría pura del lazo: inicio, captura con distancia mínima, área, validez y cierre del polígono. |
| `src/features/image-processing/usePreviewRunner.ts` | Disparo del procesado con debounce de 220 ms; primer procesado inmediato al entrar. |
| `src/utils/viewport.ts` | Lógica pura del visor: encaje, zoom anclado al cursor, límites de pan, mapeo puntero→imagen normalizada y escala visual del pincel. |
| `src/domain/hoops.ts` | Catálogo de áreas y compatibilidad (fuente `DATA/DATA.md`), orden estable de favoritos y etiquetas. |
| `src/domain/imageSettings.ts` | Ajustes neutros, límites de UI, comprobaciones de neutralidad y reinicio por sección/global. |
| `src/stores/hoopFavoritesStore.ts` | Preferencia de favoritos persistida en `localStorage` (`simple-stitch.hoop-favorites`); solo guarda IDs. |
| `src/stores/projectStore.ts` | Estado no persistido del flujo, ajustes, vista previa, errores, estados de deshacer/rehacer, cola ordenada de ediciones y secuencia de peticiones (`requestId`/`activeRequestId`) que descarta respuestas obsoletas. |
| `src/services/imageService.ts` | Invocaciones tipadas a los comandos Tauri (inspección, proceso, muestreo, selección de región, trazos, deshacer/rehacer, liberación) y normalización de errores. |
| `src/services/fileDialogService.ts` | Apertura del diálogo nativo con filtros PNG/JPG/JPEG/WebP; cancelación devuelve `null`. |
| `src/services/previewUrl.ts` | Construcción de URLs del protocolo local (`stitch://localhost` o `http://stitch.localhost` en Windows). |
| `src/types/image.ts`, `src/types/errors.ts` | Contratos TypeScript de DTOs y errores de UI. |
| `src/utils/geometry.ts` | Ajuste proporcional al área, cálculo de contraparte, detección de desbordamiento y mapeo puntero→imagen. |
| `src/utils/format.ts` | Formato de milímetros/centímetros, tamaños de archivo, formato de imagen y color hexadecimal. |
| `src/styles/base.css`, `app-shell.css`, `content-gutters.css` | Sistema visual de referencia. Cambios mínimos justificados: `--ink-4` de `#71717a` a `#6b6b74` para contraste AA (4.88:1 sobre `--paper`) y extensiones `.shell__brand-mark`, `.shell__sidebar-footer`, `.shell__status-dot`, `.shell__status-text`. |
| `src/index.css` | Solo pegamento de montaje (`#root` a altura completa, sin taps resaltados); los tokens viven en `base.css`. |
| `*.test.ts(x)` | Pruebas Vitest de catálogo, favoritos, geometría, formato, selector de archivos, estado del proyecto, pasos y comparador. |

### Responsabilidades del backend Rust

| Archivo | Responsabilidad |
|---|---|
| `src-tauri/src/lib.rs` | Registra `ImageStore`, `VectorStore`, plugins de diálogo/opener, protocolo local `stitch` y los comandos de imagen y de vectorización. |
| `src-tauri/src/commands/image_commands.rs` | Adaptadores asíncronos finos: validan/delegan en el motor, registran metadatos técnicos (formato, dimensiones, duración, píxeles cambiados, códigos de error; nunca contenido de imagen ni rutas) y devuelven DTOs. Incluye `delete_colors_in_selection` y `merge_colors_in_selection`. |
| `src-tauri/src/commands/preview_protocol.rs` | Sirve únicamente previews PNG en memoria para `/preview/{sourceId}/{original|result}` con `Cache-Control: no-store`; no acepta rutas del sistema de archivos. |
| `src-tauri/src/models/image_dto.rs`, `error_dto.rs` | DTOs serializables en `camelCase` (incluidos `EditResultDto` y `NormalizedPointDto`) y error estructurado `{ code, message }`. |
| `src-tauri/src/image_processing/error.rs` | Errores tipados con `thiserror` y códigos estables (`decode_failed`, `file_too_large`, `extension_mismatch`, `invalid_edit`, etc.). |
| `src-tauri/src/image_processing/decode.rs` | Valida extensión, tamaño (64 MB), formato real por cabecera, dimensiones (4096 px/lado, 12 MP) y decodifica a RGBA8 detectando canal alfa y píxeles transparentes. |
| `src-tauri/src/image_processing/color.rs` | Distancia de color ponderada por canal (tipo redmean, 0..255) y umbral de tolerancia. |
| `src-tauri/src/image_processing/background.rs` | `flood_fill_from` 4-conexo compartido; eliminación de fondo exterior desde los bordes y muestreo de color en coordenadas normalizadas. |
| `src-tauri/src/image_processing/mask.rs` | `CorrectionMask` editable (sin corrección / borrar / restaurar), selección de región conectada por semilla y tolerancia, y aplicación no destructiva sobre la copia. |
| `src-tauri/src/image_processing/color_removal.rs` | Operaciones semánticas `ColorDeletionOperation` (polígono normalizado + varios RGBA exactos) y `ColorMergeOperation` (polígono + RGBA exacto de origen y destino), geometría par-impar con límites incluidos, aplicación cronológica sobre el resultado cuantizado, exigencia de colores exactos en la paleta base para unir y conteo de coincidencias simulando las operaciones activas sin mutar la base. |
| `src-tauri/src/image_processing/edits.rs` | Rasterización determinista de trazos circulares e `EditHistory` cronológico compartido: deltas `PixelChange` para máscara y operaciones semánticas de color (eliminación múltiple y unión) como pasos atómicos, con deshacer/rehacer y descarte de la rama de rehacer. |
| `src-tauri/src/image_processing/adjustments.rs` | Brillo, contraste y saturación sobre RGB conservando alfa. |
| `src-tauri/src/image_processing/noise.rs` | Reducción de ruido por mediana 3×3 selectiva (suave/medio) o doble pasada completa (fuerte). |
| `src-tauri/src/image_processing/edges.rs` | Máscara de enfoque 3×3 moderada (unsharp mask) sin halos de transparencia. |
| `src-tauri/src/image_processing/quantize.rs` | Cuantización RGBA con `libimgquant` (sin dithering por defecto), reconstrucción, paleta limitada a colores visibles reales y `collect_palette_stats` con recuentos por color en orden estable. |
| `src-tauri/src/image_processing/preview.rs` | Cálculo determinista de dimensiones de preview (máx. 1024 px de lado mayor), reescalado suave o por vecino más cercano (cuantizado) y codificación PNG. |
| `src-tauri/src/image_processing/pipeline.rs` | Contrato `ImageProcessingSettings`, validación de rangos, imagen base (fondo exterior + máscara), `QuantizedBase` separado, aplicación cronológica de operaciones locales de color con guarda de paleta base y paleta final con recuentos. |
| `src-tauri/src/image_processing/session.rs` | `ImageStore`: original inmutable, máscara e historial por imagen, base cuantizada cacheada por ajustes/versión de máscara, operaciones atómicas de eliminación múltiple y unión, previews en memoria y rechazo de actualizaciones con `requestId` obsoleto. |
| `src-tauri/src/image_processing/{color_removal,pipeline,session}_tests.rs` | Módulos de pruebas Rust separados de la implementación para mantener cada archivo por debajo del límite ordinario de tamaño. |
| `src-tauri/src/vector/label_map.rs` | Mapa de etiquetas categórico a resolución completa: coincidencia RGB exacta con la paleta, alfa 0 y umbral de alfa como `OUTSIDE`, informe de transparencia parcial y recuento de componentes/huecos por etiqueta. |
| `src-tauri/src/vector/exact_frontend.rs` | `Frontend` público de VTracer que entrega el label map exacto por colores (sin reclustering ni cuantización), configuración del pipeline (Cutout + Spline/Polygon/Pixel, `color_precision = 8`, `layer_difference = 0`, `filter_speckle = 0`, sin optimizadores) y validación de opciones. |
| `src-tauri/src/vector/build.rs` | Conversión de la salida de VTracer al documento propio: átomos línea/Bézier en mm, nodos únicos, límites con identidad y usos, detección de límites compartidos y clasificación esquina/curva suave. |
| `src-tauri/src/vector/model.rs` | Modelo tipado y serializable del documento: transformación píxel→mm, colores, nodos, límites, contornos, componentes, regiones, estadísticas, advertencias y validación raster. |
| `src-tauri/src/vector/geometry.rs` | Aplanado adaptativo de Bézier con tolerancia física, áreas firmadas, límites, conversión validada a unidades enteras de Clipper2 (1.000.000/mm), unión, simplificación y punto en polígono. |
| `src-tauri/src/vector/document.rs` | Reconstrucción de estado derivado: resolución de contornos, detección de huecos y anidamiento, validación de cierre/degeneración/autointersección/límites/huecos, regiones, paleta, estadísticas y advertencias. |
| `src-tauri/src/vector/raster_compare.rs` | Validación de ida y vuelta: re-rasterización del documento por barrido con regla nonzero a la resolución original y comparación por color (IoU, cobertura, componentes y huecos). |
| `src-tauri/src/vector/edit.rs` | Operaciones vectoriales atómicas (`deleteComponent`, `assignColor`, `moveNode`, `moveControl`, `setNodeType`), validaciones, deltas de inversión e historial propio de deshacer/rehacer. |
| `src-tauri/src/vector/store.rs` | `VectorStore` en memoria: documento autoritativo por origen, historial vectorial, label map de origen, descarte de peticiones obsoletas y rechazo de ediciones con revisión raster distinta. |
| `src-tauri/src/vector/vectorize.rs` | Punto de entrada del motor: label map → pipeline VTracer → documento validado + comparación raster; resumen de transparencia para la UI. |
| `src-tauri/src/commands/vector_commands.rs`, `src-tauri/src/models/vector_dto.rs` | Comandos `inspect_vector_input`, `vectorize_image`, `get_vector_document`, `apply_vector_edit`, `undo_vector_edit`, `redo_vector_edit`, `release_vector_document` y DTOs de parámetros/envoltura. |

## Flujo de la Fase 1.4

```mermaid
flowchart TD
    A[Inicio] --> B[Nuevo proyecto]
    B --> C[Diálogo nativo PNG/JPG/WebP]
    C -->|Cancelar| C0[Sin error ni cambios]
    C -->|Archivo elegido| D[inspect_image en Rust]
    D -->|Inválido| D0[Error comprensible en UI y Sonner]
    D -->|Válido| E[Metadatos + preview original en memoria]
    E --> F[Procesar imagen]
    F --> G[Fondo exterior, regiones, goma, restauración, color, tono y detalle]
    G --> H[Máscara editable + historial + resultado final a resolución completa en Rust]
    H --> I[Zoom, pan y comparación Original / Resultado]
    I --> J[Elegir área de bastidor y tamaño del diseño]
    J --> K[Ajuste proporcional y aviso de desbordamiento]
    K --> L[Vectorizar resultado en memoria]
    L --> M[Documento vectorial validado en milímetros + comparación raster]
    M --> N[Seleccionar, recolorear, editar nodos y eliminar componentes con undo/redo]
    N --> O[Ajustes, ediciones raster y documento vectorial conservados durante la sesión]
```

## Comunicación React ↔ Tauri ↔ Rust

Comandos registrados (los argumentos viajan en `camelCase`; los structs usan `#[serde(rename_all = "camelCase")]`):

| Comando | Entrada | Salida | Notas |
|---|---|---|---|
| `inspect_image` | `{ path }` | `ImageSourceDto` | Ruta procedente del diálogo nativo; valida y guarda el original en memoria. Devuelve `sourceId`, metadatos y tamaño de preview. |
| `process_image` | `{ sourceId, settings, requestId }` | `ProcessResultDto` | Procesa la copia derivada con máscara y operaciones locales de color activas (eliminaciones y uniones en orden); actualiza la preview si `requestId` es el más reciente; devuelve `applied`, `revision`, `palette` (con `pixelCount`), `colorCount`, `hasTransparency`. |
| `sample_image_color` | `{ sourceId, normalizedX, normalizedY }` | `SampledColorDto` | Muestrea el píxel de la imagen original en coordenadas 0..1. |
| `select_region` | `{ sourceId, normalizedX, normalizedY, settings }` | `EditResultDto` | Elimina la región conectada visible bajo el clic sobre la imagen base (fondo exterior + máscara) usando el color de la semilla y `settings.background.tolerance`; acumula y registra en el historial. |
| `apply_edit_stroke` | `{ sourceId, tool, brushSize, points }` | `EditResultDto` | Aplica un trazo agrupado de `erase` o `restore`; `brushSize` en píxeles originales y `points` normalizados 0..1. |
| `delete_colors_in_selection` | `{ sourceId, polygon, colors, settings }` | `EditResultDto` | Elimina varios colores RGBA exactos de la paleta solo dentro del polígono normalizado, sobre el resultado cuantizado, como un único paso atómico; devuelve `changedPixels` total (0 si no hay coincidencias, sin añadir historial) y `canUndo`/`canRedo`. |
| `merge_colors_in_selection` | `{ sourceId, polygon, source, target, settings }` | `EditResultDto` | Convierte los píxeles del RGBA exacto `source` en el RGBA exacto `target` solo dentro del polígono, sobre el resultado cuantizado y como un único paso semántico; ambos colores deben existir exactamente en la paleta base. Devuelve `changedPixels` (0 sin coincidencias o si falta algún color en la paleta base) y `canUndo`/`canRedo`. |
| `undo_edit` / `redo_edit` | `{ sourceId }` | `EditResultDto` | Deshace o rehace cronológicamente la última operación del historial compartido (máscara, eliminación múltiple o unión de color). `EditResultDto` incluye `changedPixels`, `canUndo`, `canRedo`. |
| `release_image` | `{ sourceId }` | — | Libera la memoria de una imagen (original, máscara, historial y previews) al reemplazarla o quitarla. |
| `inspect_vector_input` | `{ sourceId }` | `VectorInputInfoDto` | Indica si el resultado procesado está listo (paleta controlada, dimensiones, revisión raster), bloqueos legibles y recuento de píxeles semitransparentes/transparentes para el umbral de alfa. |
| `vectorize_image` | `{ sourceId, params, requestId }` | `VectorizeResultDto` | Vectoriza el resultado final en memoria a resolución completa con `params` (umbral de alfa, bastidor, dimensiones físicas del diseño); descarta respuestas antiguas (`applied = false`) y devuelve el documento + estado. |
| `get_vector_document` | `{ sourceId }` | `VectorEnvelopeDto` | Documento vigente, revisión raster actual, `stale`, `canUndo` y `canRedo`. |
| `apply_vector_edit` | `{ sourceId, operation }` | `VectorEditResultDto` | Aplica una operación atómica validada (`deleteComponent`, `assignColor`, `moveNode`, `moveControl`, `setNodeType`); rechaza con `vector_stale` si la revisión raster cambió. |
| `undo_vector_edit` / `redo_vector_edit` | `{ sourceId }` | `VectorEditResultDto` | Historial vectorial propio e independiente del raster. |
| `release_vector_document` | `{ sourceId }` | — | Libera el documento vectorial y el mapa de etiquetas de origen. |

Los comandos son `async` para que el trabajo pesado no bloquee el hilo principal de la ventana.

Errores: los comandos devuelven `Result<T, CommandErrorDto>` con `{ code, message }`; el frontend los normaliza con `toUiError`. Los mensajes son comprensibles y no exponen rutas ni datos sensibles.

Vistas previas: al importar se genera un PNG reducido del original (máx. 1024 px de lado mayor) y se guarda en memoria; cada proceso guarda además el PNG reducido del resultado con la misma función de dimensiones, de modo que original y resultado comparten encuadre. Si la reducción de color está activa, el resultado se reduce con vecino más cercano para conservar exactamente los colores de la paleta y la transparencia; el visor desactiva además la interpolación CSS (`image-rendering: pixelated`) en ese modo. El WebView carga las imágenes por `stitch://localhost/preview/{sourceId}/{original|result}?v={revision}` (en Windows Tauri lo expone como `http://stitch.localhost/...`). No se transfieren arrays JSON ni base64 de imagen, no se habilita el plugin de sistema de archivos y la ruta no puede salir del almacén en memoria. `capabilities/default.json` conserva `core:default`, `opener:default` y `dialog:allow-open`.

Concurrencia: cada petición de procesado lleva un `requestId` creciente. El frontend ignora respuestas cuyo `requestId` ya no es el activo (`activeRequestId`); el backend rechaza actualizaciones con `requestId` menor que el último aplicado y responde `applied: false`. Las ediciones de máscara se encadenan en una cola ordenada en el store y cada una dispara una nueva petición de vista previa sin bloquear la interfaz.

## Flujo de procesamiento de imagen

El pipeline es determinista y se ejecuta siempre sobre una copia RGBA derivada; la imagen original almacenada nunca se modifica. Con los ajustes por defecto y la máscara vacía el resultado es idéntico al original.

| # | Paso | Implementación real |
|---|---|---|
| 1 | Decodificación RGBA | `decode.rs`: extensión + formato real por contenido (deben coincidir), tamaño ≤ 64 MB, lado ≤ 4096 px, píxeles ≤ 12 000 000; `image` decodifica a RGBA8. |
| 2 | Fondo exterior | Si está activado y hay color de muestra: flood fill 4-conexo desde todos los bordes (`background::flood_fill_from`); un píxel coincide si es transparente o su distancia ponderada `sqrt((2·dr² + 4·dg² + 3·db²)/9)` al color es ≤ `tolerancia/100 · 255`. Solo se vuelven transparentes los píxeles alcanzables; las zonas interiores desconectadas se conservan. |
| 3 | Máscara de correcciones | `mask::CorrectionMask` a resolución completa: `EDIT_ERASE` deja el píxel en `[0,0,0,0]`; `EDIT_RESTORE` copia el píxel exacto de la original (RGB y alfa originales, sin aproximaciones). Se aplica después del fondo exterior y antes de los ajustes, por lo que cambiar color, tono o detalle nunca destruye las correcciones. |
| 4 | Ajustes tonales | Brillo: suma `valor/100 · 255`; contraste: `(canal − 128) · (1 + valor/100) + 128`; saturación: `luma + (canal − luma) · (1 + valor/100)` con luma Rec.709. Orden brillo → contraste → saturación; alfa intacto. |
| 5 | Reducción de ruido | Mediana 3×3: `Suave` reemplaza outliers con diferencia ≥ 32 si todos menos un vecino coinciden con el mediano; `Medio` usa umbral 16 y hasta dos vecinos discrepantes; `Fuerte` aplica dos pasadas completas. Alfa intacto y vecinos transparentes excluidos. |
| 6 | Definición de bordes | Unsharp mask 3×3 con pesos gaussianos `[1 2 1]²/16` e intensidad `sharpness/100` (máx. 1.0). Vecinos transparentes se sustituyen por el píxel central para evitar halos; afecta bordes rasterizados, no vectoriza. |
| 7 | Cuantización | Al final, si está activa: `libimgquant` 3.0 con máximo de colores y dithering opcional (0 por defecto). Se reconstruye la imagen desde paleta/índices, los píxeles originalmente transparentes se fuerzan a alfa 0. Esta es la base cuantizada separada de las eliminaciones locales. |
| 8 | Operaciones locales de color | Si la cuantización está activa, se aplican en orden cronológico las operaciones semánticas activas sobre una copia de la base cuantizada: eliminación de uno o varios colores (los píxeles visibles con RGBA exacto coincidente pasan a transparente) y unión dirigida (los píxeles con el RGBA exacto de origen pasan exactamente al RGBA de destino). Solo se consideran píxeles cuyo centro cae dentro del polígono (regla par-impar, límites incluidos). Una unión solo se aplica si origen y destino existen exactamente en la paleta base; si falta alguno se omite sin aproximar ni introducir colores ajenos. No hay tolerancia difusa, interpolación ni promediado. |
| 9 | Paleta y preview | `collect_palette_stats` recalcula los colores visibles reales y el recuento de píxeles de cada uno: conserva los colores presentes, retira los que ya no aparecen y mantiene orden estable. `build_preview_with`: lado mayor ≤ 1024 px con proporción conservada y PNG con compresión rápida. Sin cuantización usa interpolación triangular; con cuantización usa vecino más cercano para copiar píxeles reales con su alfa y no introducir colores ajenos a la paleta. La misma función de dimensiones se usa para original y resultado, así que comparten encuadre. |

Estados de la UI: los sliders actualizan el estado inmediatamente y `usePreviewRunner` agrupa peticiones con 220 ms de debounce; el primer resultado al entrar en el editor se solicita sin espera. `Restablecer` por sección o global devuelve los valores neutros de los ajustes y regenera el resultado sin borrar la máscara ni el historial de ediciones.

### Máscara, regiones, goma e historial

- **Fondo exterior** y **selección de regiones** son modalidades separadas. La segunda se activa desde el panel Fondo o con la herramienta Región del visor.
- La selección de región calcula un flood fill 4-conexo desde el píxel pulsado sobre la **imagen base visible** (original con fondo exterior y máscara ya aplicados). El color de referencia es el de la semilla y la tolerancia es `settings.background.tolerance`; solo se incluyen píxeles con alfa > 0 dentro del umbral. Los píxeles transparentes (originales, eliminados o pintados con goma) no forman parte de la región ni sirven de puente, de modo que la selección no atraviesa contornos ni zonas ya eliminadas. Los bordes antialias solo se eliminan si su distancia de color entra en la tolerancia elegida.
- Cada selección escribe `EDIT_ERASE` y se acumula: las selecciones previas se conservan. Hacer clic sobre una zona ya transparente no añade historial.
- **Goma** pinta `EDIT_ERASE` con un pincel circular de diámetro ajustable en píxeles de la imagen original (1–200 en UI, máximo 256 en motor). **Restaurar** pinta `EDIT_RESTORE` y recupera el píxel original exacto, incluida su transparencia original.
- Los puntos del trazo se dibujan de forma provisional en el canvas (goma con `destination-out`; restauración con una máscara temporal y la preview original) y se envían agrupados a Rust al soltar el puntero, con separación mínima de 0,5 px originales. Rust rasteriza los segmentos con distancia punto-centro ≤ radio, de forma determinista.
- **Historial**: `edits::EditHistory` guarda operaciones con deltas `PixelChange { index, before, after }` para la máscara y operaciones semánticas (`ColorDeletionOperation`) para las eliminaciones de color, sin copiar la imagen RGBA ni la máscara por trazo. Deshacer y rehacer aplican o revierten en orden cronológico; una operación nueva tras deshacer descarta la rama de rehacer; los trazos y eliminaciones sin cambios no se registran. La máscara se comparte por `Arc` y solo se clona si un procesado simultáneo mantiene una instantánea (`Arc::make_mut`).
- **Zoom y pan**: `src/utils/viewport.ts` concentra el encaje, el zoom anclado al cursor (rueda y botones, 100–800 % respecto al encuadre ajustado), los límites de desplazamiento y el mapeo puntero→imagen normalizada. El zoom solo cambia la transformación CSS del escenario: no modifica la resolución, no transfiere imágenes y no dispara procesamiento en Rust. El pan se realiza con la herramienta Mover o con el botón central del ratón; Ajustar vuelve al encuadre centrado. El diámetro visual del pincel y del trazo se deriva del ancho mostrado y de las dimensiones reales de la imagen.

### Operaciones de color con lazo: eliminación múltiple y unión dirigida

- **Dos modos en la pestaña Color:** el selector «Eliminar colores / Unir colores» muestra solo los controles del modo activo y conserva la paleta existente. Cambiar de modo limpia la selección de colores pero mantiene el lazo activo.
- **Eliminar colores en selección:** activar **Lazo** → dibujar y soltar para cerrar el polígono → seleccionar una o varias muestras de la paleta mediante clic (sin Ctrl ni Shift; otro clic sobre la misma muestra la deselecciona) → pulsar **«Eliminar colores en selección»**. Cada muestra seleccionada muestra anillo y `aria-pressed`; el panel indica cuántos colores están seleccionados y ofrece **Limpiar selección**. El lazo se conserva tras aplicar la operación para seguir corrigiendo la misma zona; **Limpiar lazo** o `Esc` elimina la selección temporal sin tocar el historial.
- **Unir colores en selección:** activar **Lazo** → el primer color de la paleta que se elige es el **Origen** (se reemplazará) y el segundo el **Destino** (se conservará) → pulsar **«Unir colores en selección»**. El bloque de roles muestra ambos colores y recuentos, marca cada muestra con «Origen»/«Destino», permite **Intercambiar** la dirección e impide usar el mismo color en ambos papeles. Un tercer clic inicia una selección nueva; la acción permanece deshabilitada hasta tener lazo válido y dos colores distintos. El color de destino no necesita aparecer dentro del lazo, solo existir en la paleta.
- **Captura del lazo:** `PreviewCompare` convierte cada posición del puntero a coordenadas normalizadas con la misma matemática de `viewport.ts` que el muestreo, la región y el pincel. Los puntos se agrupan durante el gesto (separación mínima de 1 px original) y se emite un único polígono al soltar; no se invoca Rust por movimiento. El contorno se dibuja en un SVG superpuesto a la escena con relleno azul translúcido discreto y trazo discontinuo mientras se dibuja.
- **Geometría:** el backend valida el polígono (al menos 3 puntos finitos en 0..1) y prueba cada centro de píxel con regla par-impar; los puntos sobre un lado o vértice se consideran dentro. El recorrido se limita al rectángulo envolvente del polígono. Un lazo nuevo reemplaza la selección activa sin modificar operaciones ya aplicadas.
- **Identidad exacta del color:** cada muestra de la paleta se identifica por sus valores RGBA exactos (`r, g, b, a`). La eliminación solo afecta píxeles visibles cuyo RGBA coincida exactamente con alguno de los colores seleccionados; la unión reemplaza el RGBA exacto de origen por el RGBA exacto de destino, sin promediar, interpolar, mezclar ni generar un tercer color. Los píxeles transparentes y los colores distintos del origen no se tocan. Ningún color parecido se modifica por aproximación.
- **Aislamiento espacial:** cada operación usa su propio polígono. Los colores ajenos dentro del lazo y las apariciones de los colores afectados fuera del lazo permanecen intactos.
- **Persistencia y reprocesado:** las operaciones se guardan de forma semántica y compacta (`{ polygon, colors }` o `{ polygon, source, target }`), no como copias RGBA. `ImageStore` mantiene una base cuantizada (`QuantizedBase`) separada de las operaciones locales y la reutiliza mientras no cambien ajustes ni máscara; al reprocesar por cambios de ajustes o cuantización se reconstruye la base y se reaplican las operaciones activas en orden cronológico. En una unión se exige que origen y destino existan exactamente en la nueva paleta base; si alguno falta, la operación no se aplica ni aproxima una conversión, pero permanece registrada para reaplicarse si esos colores exactos vuelven a producirse. Si la reducción de colores se desactiva no hay paleta cuantizada: las operaciones se conservan en el historial sin aplicarse hasta reactivarla.
- **Historial y paleta:** cada acción (aunque elimine varios colores) se registra como un único paso atómico solo si `changedPixels > 0`; sin coincidencias se informa en la UI y no se añade paso al historial ni se relanza procesado. Después de cada operación, `collect_palette_stats` recalcula los colores y recuentos reales: un color que sigue apareciendo en otra zona permanece con su recuento actualizado; uno sin píxeles visibles desaparece de la paleta. El panel Color muestra el recuento bajo cada muestra y la referencia de los colores seleccionados o de los roles de unión.

### Indicador de procesamiento

- `PreviewCompare` renderiza un indicador indeterminado debajo del canvas, dentro del mismo contenedor del visor: icono `LoaderCircle` de Lucide con rotación discreta (0.9 s) y texto **«Procesando imagen…»**. No muestra porcentajes ni progreso inventado.
- El espacio está reservado siempre (`min-height: 24px`), por lo que aparecer y desaparecer no desplaza el comparador ni el panel.
- Se controla con el estado real `isProcessing` de `projectStore`, activado al comenzar cada solicitud de `usePreviewRunner` y desactivado al aplicarse la respuesta vigente o al producirse un error. Las respuestas o errores obsoletos no modifican el indicador de una solicitud más reciente; al importar otra imagen o limpiar el proyecto el estado se reinicia.
- La animación se desactiva con `prefers-reduced-motion: reduce`. El pequeño texto «Procesando…» de la barra superior se retiró para no duplicar indicadores; esa zona muestra solo dimensiones y transparencia cuando existe vista previa.

## Vectorización y documento vectorial (Fase 1.4)

### Entrada y mapa de etiquetas

- La entrada es el resultado final que `ImageStore` conserva en memoria a resolución completa después de fondo exterior, máscara, ajustes tonales, ruido, bordes, cuantización y operaciones de color por lazo. No se relee el archivo, no se usa la preview de 1024 px ni se reconstruye nada desde el frontend.
- `label_map.rs` asigna cada píxel a una etiqueta de color con **coincidencia RGB exacta** contra la paleta visible del procesamiento; nunca usa distancias perceptuales ni vuelve a cuantizar. Un píxel visible con un RGB fuera de la paleta es un error explícito (`unmapped_color`).
- La transparencia no es un color: alfa 0 y alfa inferior al umbral configurable (1–255, 128 por defecto) son `OUTSIDE`; no generan regiones ni rellenos artificiales. El umbral solo decide la inclusión geométrica y nunca mezcla colores. La UI muestra cuántos píxeles semitransparentes hay antes de vectorizar y avisa tras vectorizar con el umbral aplicado.
- Si la reducción de colores está desactivada no hay paleta controlada: `inspect_vector_input` y `vectorize_image` lo indican y la UI pide volver a Procesamiento en lugar de cuantizar en silencio.

### VTracer 1.0 (biblioteca, sin proceso externo)

- Se usa `vtracer` 1.0.0 como biblioteca dentro del proceso Rust. El modo principal es `Clustering::ColorCluster` + `Hierarchical::Cutout` (mosaico sin costuras: cada frontera compartida se ajusta una sola vez y ambas caras la referencian) + `FitMode::Spline`, con `color_precision = 8`, `layer_difference = 0`, `filter_speckle = 0`, `max_colors = None` y paleta automática vacía; los optimizadores de VTracer se desactivan para no redondear ni reescribir la geometría.
- Para garantizar etiquetas y colores exactos se implementa un `Frontend` categórico propio (`exact_frontend.rs`) con la interfaz pública de VTracer: una capa por color visible con su máscara exacta y su RGB real. Los fitters de color de VTracer se sustituyen por `Identity`.
- Ajustes iniciales de curvas: `corner_threshold = 60°`, `length_threshold = 4 px`, `splice_threshold = 45°`, `max_iterations = 10`, `simplify = 1.5 px` (desactivable con `0`). Los umbrales de simplificación están en píxeles de la imagen; no son tolerancias físicas.
- La salida de VTracer se valida: cualquier color ajeno a la paleta se rechaza en lugar de aceptarse en silencio.

### Modelo y geometría

- El documento (`VectorDocument`, esquema v1) es la fuente de verdad y no el SVG: paleta con RGB exacto, regiones por color, componentes conectados, contornos con orientación y huecos, nodos de anclaje con tipo esquina/curva suave, límites con identidad propia y usos por componente/contorno, transformación píxel → mm del diseño (`scale_x`, `scale_y` a partir de las dimensiones reales elegidas en Bastidor, posición centrada en el bastidor, tolerancia de aplanado) y estadísticas/validación.
- Cada segmento entre nodos es un límite único. Si dos regiones comparten una frontera, ambas referencian el mismo límite con orientaciones opuestas: editar un nodo o una manija actualiza ambas geometrías en la misma operación. Los segmentos sin longitud y las curvas reversibles se tratan de forma exacta (invertir un cúbico intercambia sus controles).
- La geometría se guarda en milímetros locales del diseño; las coordenadas de imagen en píxeles solo viven en la transformación. Las áreas y distancias expuestas a la UI están en mm y mm².
- `clipper2-rust` 2.0.4 se usa para validar y operar: conversión enterada a 1.000.000 unidades/mm con comprobación de finitud, rango y desbordamiento; unión de los anillos de un componente para detectar autointersecciones comparando el área firmada resultante con el área neta; detección de contención de huecos y de anidamiento entre componentes; simplificación disponible sobre polígonos con presupuesto físico. No se une indiscriminadamente un mismo color: las islas siguen siendo componentes separados.
- El aplanado de Bézier es adaptativo y determinista (De Casteljau), conserva extremos y usa `min(0,05 mm, 0,25 px proyectados a mm)` como tolerancia física.

### Validación de calidad

- Tras vectorizar y tras cada edición se recalcula: cierre de contornos, valores finitos, área no nula, límites dentro del diseño, huecos dentro del contorno exterior, autointersecciones, regiones, paleta, estadísticas y advertencias.
- La validación de ida y vuelta re-rasteriza el documento a la resolución original mediante barrido con regla `nonzero` y lo compara por color con el mapa de etiquetas: IoU, diferencia de cobertura, píxeles distintos, componentes esperados (8-conexión) frente a vectoriales y huecos esperados (fondo encerrado) frente a vectoriales. En modo `Pixel` la correspondencia es exacta; en `Spline` se admiten y reportan desviaciones controladas.
- Los componentes por debajo de 0,8 mm² se marcan como aviso (hipótesis de investigación), nunca se eliminan automáticamente. También se advierte sobre problemas topológicos, transparencia parcial y desviación raster.
- Revisiones: cada documento registra `sourceId`, revisión raster, dimensiones raster, configuración del motor, bastidor y dimensiones físicas. Si el raster o el diseño cambian, el documento queda obsoleto: la UI lo indica, bloquea edición/comparación raster y pide volver a vectorizar; el backend rechaza ediciones con `vector_stale`.

### Editor, edición e historial

- Visor SVG nativo (sin Konva ni librerías gráficas): los componentes se dibujan desde los límites tipados; la comparación superpone la preview del raster de la **misma revisión** (solo raster, solo vector o superpuesto con opacidad). Zoom/pan reutilizan `viewport.ts` (100–800 %), con ajuste a ventana y barra de escala en milímetros.
- Selección de componentes por clic; panel con color, área mm², tamaño mm, nodos, huecos, límites compartidos y estado. Reasignar color cambia solo la asignación de hilo; eliminar componente es explícito y no afecta a otros componentes del mismo color.
- Edición de nodos: activar «Editar nodos» con un componente seleccionado muestra solo sus nodos (rombo = esquina, círculo = curva suave) y manijas Bézier. Arrastrar es provisional en el frontend (sin llamadas por movimiento); al soltar se envía una única operación atómica a Rust. `Esc` cancela el arrastre. Se puede convertir un nodo entre esquina y curva suave; mover un nodo traslada sus manijas adyacentes; mover una manija de un límite compartido actualiza ambas regiones.
- Ediciones inválidas (fuera del diseño, nodo no finito, segmento sin longitud, color inexistente, tipo repetido) se rechazan sin modificar el documento ni el historial. Las manijas pueden sobresalir ligeramente del área (overshoot normal del ajuste de curvas), con un margen acotado.
- Historial vectorial propio (`VectorHistory`) independiente del historial raster: deshacer/rehacer deterministas con deltas de inversión (posición y controles previos, instantánea mínima del componente eliminado). Regresar a Procesamiento conserva el historial raster y las operaciones vectoriales no lo destruyen.
- La petición de vectorización es explícita y asíncrona con `requestId` creciente; el backend descarta resultados antiguos y el frontend ignora respuestas/errores obsoletos. No hay porcentajes de progreso ni paralelismo Rayon.

## Catálogo de bastidores

El catálogo vive en `src/domain/hoops.ts` (fuera de los componentes visuales) y representa **áreas de bordado utilizables**, no dimensiones exteriores del bastidor. La compatibilidad se muestra como metadato; el flujo nunca pide seleccionar una máquina.

| Preset | PE460L | BP1430L | Nota |
|---|---|---|---|
| 20 × 60 mm | Documentado | No confirmado | Área del bastidor pequeño PE460L. |
| 30 × 50 mm | Documentado | No confirmado | Área alternativa del bastidor pequeño PE460L. |
| 40 × 30 mm | Documentado | No confirmado | Área alternativa del bastidor pequeño PE460L. |
| 100 × 100 mm | Documentado | Incluido | Área común confirmada. |
| 130 × 180 mm | No compatible como patrón continuo | Incluido | Bastidor incluido en BP1430L. |
| 160 × 260 mm | No compatible | Incluido | Área máxima de BP1430L. |

- No se ofrece **170 × 100 mm** como área continua (bastidor físico de reposicionamiento de PE460L) ni **360 × 360 mm** (no corresponde a las máquinas objetivo).
- Compatibilidad no documentada se marca **No confirmado** y no se presenta como compatible.
- Favoritos: el usuario marca/desmarca cualquier preset; los favoritos se guardan en `localStorage` y se ordenan primero conservando el orden estable del catálogo en ambos grupos.
- Escalado: el ajuste inicial encaja la imagen en el área útil conservando la proporción en píxeles y centrándola; no se asume DPI físico. El usuario puede editar ancho o alto en milímetros y la otra dimensión se recalcula. Si el diseño supera el área se muestra un aviso visible (marco discontinuo rojo + banner) sin deformar la imagen.
- No se inventan márgenes de seguridad universales; los márgenes configurables pertenecen a etapas posteriores.

## Dependencias incorporadas y reutilizadas

**Frontend:** se reutilizaron las dependencias ya presentes en `package.json` (`react-router`, `zustand`, `sonner`, `lucide-react`, `@tauri-apps/api`, `@tauri-apps/plugin-dialog`). No se instaló `react-router-dom`, Konva, Redux, Axios, TanStack Query ni bibliotecas de componentes. Se añadió como dependencia de desarrollo **`vitest` 5.1.2** para cumplir las comprobaciones de frontend solicitadas (el proyecto no tenía runner de pruebas); scripts `npm test` y `npm run typecheck`.

**Rust:** se reutilizaron `serde` y `serde_json`. Se añadieron:

- `image` 0.25.10 con `default-features = false` y features `png`, `jpeg`, `webp` (MSRV 1.88): decodificación, buffers RGBA8, reescalado y codificación PNG de previews.
- `libimgquant` 3.0.0 con `default-features = false` (MSRV 1.85): cuantización RGBA con alfa; desactivar `threads` evita incorporar `rayon`.
- `thiserror` 2.0: errores tipados del motor.
- `vtracer` 1.0.0 (MIT OR Apache-2.0): motor de vectorización usado como biblioteca (Cutout + Spline, frontend categórico propio, color fitters/optimizadores sustituidos). Trae `visioncortex` 0.9.3 y `flo_curves` como dependencias transitivas.
- `visioncortex` 0.9.3 declarada de forma explícita y fijada a la misma versión transitiva de VTracer: se necesita su `BinaryImage` para construir `RegionMask` en el frontend categórico.
- `clipper2-rust` 2.0.4 (BSL-1.0, MSRV 1.77): validación geométrica con enteros de 64 bits, unión/área firmada, contención, PolyTree disponible y simplificación con presupuesto físico.

No se añadieron `palette` (se usa una distancia RGB ponderada determinista y suficiente para la tolerancia de fondo), `fast_image_resize` (no se midió cuello de botella en previews), `tracing` (no hay pipeline de suscriptor; se registran metadatos técnicos y códigos de error por `stderr` sin contenido de imagen), `rayon` (no se demostró necesidad de paralelismo) ni crates de bordado (fuera de alcance). No se usa `vtracer-cli` ni procesos externos.

## Pruebas y criterios de calidad

Resultados obtenidos en este entorno:

| Comando | Resultado |
|---|---|
| `cd src-tauri && cargo test --lib` | **145 pruebas superadas**, 0 fallos (107 previas + 38 de vectorización). |
| `cd src-tauri && cargo fmt --check` | Código formateado (sin diferencias). |
| `cd src-tauri && cargo clippy --all-targets` | Sin advertencias. |
| `npm test` | **106 pruebas superadas** en 18 archivos (Vitest). |
| `npm run typecheck` | Sin errores de TypeScript. |
| `npm run build` | `tsc && vite build` correcto. |
| `impeccable.cmd detect src/features/vectorization` | 0 anti-patrones tras corregir dos avisos de tokens (ver sección Impeccable). |

Cobertura de pruebas Rust (fixtures sintéticos, sin depender de archivos externos): decodificación PNG/JPEG/WebP con dimensiones y alfa; rechazo de bytes inválidos, extensión no admitida, contenido que no coincide con la extensión y desbordamiento de dimensiones/píxeles; original sin mutación; ajustes neutros idénticos; reinicio equivalente al original; eliminación de fondo conectado a bordes; conservación de zonas interiores desconectadas; tolerancia; muestreo de color; letras O, A, B y R con fondo exterior e interiores seleccionados por separado (incluida la acumulación de dos huecos de B y deshacer/rehacer); logotipos planos de dos y tres colores sobre fondo blanco y de color; tolerancias que no atraviesan el contorno oscuro y respetan antialias; regiones transparentes que no sirven de puente; goma y restauración recuperando exactamente los píxeles y el alfa originales; restauración tras eliminación exterior de un píxel semitransparente; correcciones que sobreviven a cambios de color, tono y detalle; trazos unitarios, segmentos sin huecos, validación y determinismo; historial cronológico compartido por deltas y operaciones semánticas, con descarte de rama de rehacer; selección sobre exterior ya transparente sin añadir historial; brillo/contraste/saturación; ruido que elimina motas sin destruir bloques; nitidez con alfa intacto; cuantización con máximo de colores, paleta y recuento iguales a los colores reales del resultado; preview con vecino más cercano sin colores ajenos a la paleta y con transparencia conservada; **eliminación selectiva de color**: color dentro/fuera del polígono, varios colores dentro, letras y dibujo separado con el mismo color, varias letras, polígonos rectangulares/triangulares/irregulares, centros de píxel sobre límites, píxeles transparentes o con otro alfa, colores parecidos que no se eliminan, operación sin coincidencias, eliminaciones sucesivas y sobre la misma selección, conteo con eliminaciones existentes, validación de polígono/color, reaplicación tras reprocesar con los mismos colores cuantizados, paleta/recuentos tras eliminar, caché de base invalidada por máscara y reutilizada por eliminaciones de color, cronología con goma, roundtrip PNG→cuantización→eliminación→preview real sin colores ajenos; determinismo del pipeline; rechazo de ajustes fuera de rango; actualización de preview con rechazo de peticiones obsoletas; **eliminación múltiple y unión de colores**: selección de varios colores en un mismo polígono, color igual fuera del lazo intacto, otros colores intactos, RGBA exacto, transparencia y recuentos de paleta, ausencia de coincidencias sin historial, deshacer/rehacer en un único paso atómico, unión dirigida e inversa, conservación del origen fuera del lazo, validación de colores iguales o inexistentes, guarda de la paleta base, reaplicación tras cambiar ajustes y reprocesar, cronología compartida con goma y restauración.

Cobertura Rust añadida en Fase 1.4: mapa de etiquetas (coincidencia RGB exacta, exclusión de transparencia, umbral de alfa sin colores mezclados, rechazo de color ajeno, conservación de píxeles, componentes 8-conexos y huecos encerrados); geometría (aplanado Bézier con extremos preservados y refinamiento por tolerancia, determinismo, áreas firmadas, límites, unidades Clipper2 con validación y desbordamiento, unión de anillos, simplificación con error, punto en polígono); VTracer (modo Pixel con ida y vuelta exacta en letra O, Spline con color exacto y hueco conservado, círculo con curvas y nodos suaves, colores adyacentes con límites compartidos en sentidos opuestos y sin costuras en Spline, islas desconectadas del mismo color, isla de 1 px avisada sin eliminar, letra B con dos huecos, esquinas agudas en triángulo/A/M, transformación física a mm y posición en bastidor, transparencia exterior sin color de hilo, transparencia parcial con aviso y umbral, determinismo, validación de opciones); edición (reasignación de color con regiones y comparación actualizada, eliminar componente y restaurar, mover nodo compartido actualizando ambas regiones, mover control Bézier, alinear manijas al convertir en curva suave y volver a esquina, rechazo de ediciones inválidas sin tocar documento ni historial, deshacer/rehacer vacíos); almacén (aplicar petición más reciente y descartar obsoletas, editar solo con la misma revisión raster y `vector_stale`, undo/redo, liberación).

Cobertura frontend añadida en Fase 1.4: dominio del documento vectorial (rutas `d` con orientación de límites compartidos, contornos con huecos, inversión exacta de curvas cúbicas, manijas por nodo, movimiento provisional de nodo que traslada manijas y afecta a ambas regiones, movimiento de manija compartida, descripción de componentes y mapeo escenario ↔ mm); store de vectorización (parámetros físicos de bastidor/diseño, petición sin bastidor rechazada, descarte de respuestas y errores obsoletos, errores comprensibles, consulta de entrada y bloqueos, recuperación del documento y `stale`, bloqueo de edición por obsolescencia o cambio de diseño, edición confirmada con limpieza de selección, `vector_stale` de Rust, deshacer/rehacer, selección/edición, cambio de origen con liberación); visor SVG (componentes y colores desde límites tipados, solo raster / solo vector / superposición con opacidad, nodos y manijas solo del componente seleccionado en modo edición, ocultación fuera de edición o con documento bloqueado, controles de zoom/ajuste/escala); vista (estado inicial y bloqueos, documento con visor/paleta/calidad, indicador de vectorización, avisos de raster o diseño cambiados con comparación y edición bloqueadas, selección con datos y acciones, error descartable, aviso de alfa parcial) y flujo de pasos actualizado a Imagen → Procesamiento → Bastidor → Vectorización.

Cobertura frontend previa: catálogo de bastidores y compatibilidad; orden de favoritos; persistencia y rehidratación de favoritos; geometría de encaje y desbordamiento; formato de mm/cm; selector nativo (selección y cancelación); estado del proyecto (selección de bastidor, reinicio, petición de preview, descarte de respuestas obsoletas, errores, selección de región con tolerancia activa, trazos agrupados, eliminación de color con polígono y RGBA exacto, ausencia de preview ante cero coincidencias, errores, deshacer/rehacer y limpieza de historial al importar); identidad de color exacta, búsqueda de la muestra vigente, recuentos actualizados y habilitación de la acción; lógica del lazo (inicio, distancia mínima, validez/cierre, sustitución y mapeo con zoom/pan); panel Color (muestras seleccionables, recuentos, referencia seleccionada, acción explícita y estados deshabilitados); visor (canvas de resultado, comparador con etiquetas/recorte/rango, controles de zoom y porcentaje, pistas de herramienta, pincel, superposición del lazo, vista pixelada al conservar paleta); geometría del visor (encaje, zoom anclado al cursor, límites de pan, mapeo puntero→imagen con zoom y desplazamiento, escala del pincel); URLs de preview; selección múltiple y deselección de muestras sin modificadores, depuración tras actualizar la paleta, limpieza de selección, roles origen/destino, intercambio de dirección, conservación del lazo en las transiciones del panel Color, habilitación de eliminar y unir, envío de una sola llamada con polígono y colores/origen/destino exactos, actualización de paleta y estados tras eliminar o unir, ausencia de preview ante cero coincidencias, ciclo de vida del indicador de procesamiento (visible durante la solicitud vigente, oculto en éxito y error, respuestas y errores obsoletos no lo desactivan), indicador bajo el canvas con icono `LoaderCircle` y texto «Procesando imagen…».

**Verificación de arranque nativo:** `npm run tauri dev` se ejecutó al cierre de la fase anterior para comprobar que la ventana nativa compila y arranca con los comandos registrados; se cerró de forma controlada. Queda pendiente el recorrido interactivo manual completo con una imagen real (importar → procesar → reducir colores → lazo → eliminar/unir → bastidor → vectorizar → comparar raster/vector → seleccionar región → mover nodo → suavizar curva → eliminar componente → undo/redo → volver a Procesamiento → cambiar raster y comprobar obsolescencia → volver a vectorizar) y `npm run tauri build`, ya que no es posible inspeccionar visualmente la ventana desde este entorno. Las comprobaciones de píxeles, máscara, paleta, preview, geometría vectorial, colores exactos, huecos, límites compartidos, áreas, edición, historial, estados de UI y coordenadas se cubren con las pruebas unitarias descritas.

## Limitaciones conocidas

- No hay persistencia de proyectos ni de proyectos recientes: ajustes, máscara, historial y vista de zoom se conservan solo durante la sesión de la aplicación.
- La orientación EXIF y los perfiles de color de entrada no se gestionan explícitamente (queda pendiente en `DATA.md`).
- El procesamiento trabaja a resolución original hasta 12 MP / 4096 px y sin SIMD; en imágenes grandes los filtros de mediana, la rasterización de trazos extensos o la reconstrucción de la imagen base al seleccionar una región pueden tardar; el debounce de 220 ms agrupa cambios de ajustes y los comandos son asíncronos.
- La eliminación de fondo es por color y conectividad 4-conexa; la selección de región usa semilla y tolerancia, no segmentación semántica de fondos complejos (fotografías, cabello o degradados amplios). Un contorno de color muy próximo al fondo puede requerir ajustar la tolerancia o retocar con goma/restauración.
- La máscara, las operaciones de color (eliminación múltiple y unión) y el historial viven en memoria por imagen y no se exportan; la selección del lazo es temporal y tampoco se persiste. El historial guarda deltas de píxeles y operaciones semánticas sin límite explícito de pasos, por lo que sesiones muy largas ocupan memoria proporcional a los píxeles modificados.
- Las operaciones de color por lazo exigen reducción de colores activa y comparan el RGBA exacto de la paleta sin aproximación; si un cambio de ajustes o de cuantización hace desaparecer un color exacto, la eliminación conservada no afecta a ese color y la unión no se aplica hasta que origen y destino vuelvan a existir exactamente. Los polígonos se evalúan con regla par-impar y límites incluidos; un lazo auto-intersectado sigue esa regla y no se puede editar después de cerrarlo (se limpia o se sustituye).
- `ImageStore` mantiene en caché la base cuantizada a resolución completa mientras no cambian ajustes ni máscara, además del original y las previews; en imágenes muy grandes esto supone memoria adicional temporal.
- El zoom va de 100 % (encaje ajustado) a 800 % y es solo visual: la preview mantiene como máximo 1024 px de lado mayor, aunque la máscara, la base cuantizada y el procesado trabajan a resolución completa. El tamaño de pincel se expresa en píxeles de la imagen original.
- La preview cuantizada usa vecino más cercano para no introducir colores ajenos a la paleta; al reducir mucho una imagen pueden perderse detalles de 1 px en la vista previa aunque el resultado completo los conserve. El visor desactiva la interpolación CSS en ese modo.
- El protocolo local `stitch://` se sirve como `http://stitch.localhost` en Windows; el objetivo de la fase es Windows 10/11 y no se validó en macOS/Linux.
- `src/styles/base.css` importa Albert Sans desde Google Fonts; sin conexión se usa la pila de respaldo del sistema.
- El documento vectorial, su historial y el mapa de etiquetas de origen viven en memoria de la sesión: no se persisten ni se exportan a SVG/archivo.
- La edición de nodos mueve un nodo o una manija por gesto; no hay selección múltiple de nodos, alineación, snapping ni eliminación de nodos. La simplificación manual de regiones y la reparación geométrica guiada no están implementadas: la validación detecta y advierte, y las ediciones inválidas se rechazan.
- Los controles Bézier pueden sobresalir ligeramente del área del diseño (overshoot normal del ajuste de curvas); los nodos de anclaje sí quedan restringidos al área.
- La comparación visual usa la preview raster de la misma revisión (≤ 1024 px de lado mayor) como referencia; la validación numérica de ida y vuelta se ejecuta a resolución completa en Rust.
- La vectorización no se puede cancelar a mitad del cálculo en Rust: se descartan resultados obsoletos y el frontend evita solicitudes duplicadas. Cuando el raster o el diseño cambian, el documento queda obsoleto y la UI bloquea edición y comparación raster para no superponer revisiones distintas.
- Puntadas, simulación y exportación PES no existen todavía y no se presentan como implementados.

## Impeccable y sistema visual

- `PRODUCT.md`: verdad de producto actualizada a la Fase 1.4 (vectorización, documento editable y límites).
- `DESIGN.md` y `.impeccable/design.json`: sistema visual real (tokens, tipografía, layout, componentes y reglas), con `--ink-4` en `#6b6b74` para contraste AA y textos auxiliares mínimos de 12 px. `DESIGN.md` documenta la barra de herramientas, el visor, el indicador de procesamiento, la superposición del lazo, los controles de paleta/operaciones de color y los componentes de la pantalla de vectorización.
- `.impeccable/config.json`: configuración local mínima.
- `.impeccable/surfaces/new-project-flow.md`: brief de superficie actualizado al flujo de cuatro pasos y al editor vectorial.
- Se reutilizaron `src/styles/base.css`, `app-shell.css` y `content-gutters.css` sin duplicar reglas ni crear un sistema paralelo; los estilos de herramientas, lazo, pincel, zoom, paleta seleccionable, operaciones de color e indicador de procesamiento viven en `src/features/image-processing/processing.css`, y los del visor vectorial, editor de nodos y paneles de vectorización en `src/features/vectorization/vectorization.css`, siempre con los tokens existentes.
- El detector de Impeccable se ejecutó sobre `src` en fases anteriores (avisos preexistentes en `hoop.css`, `main.tsx` y `base.css` fuera de esta tarea). En esta entrega, `impeccable.cmd detect src/features/vectorization` devolvió 0 anti-patrones tras corregir dos avisos de tokens (color literal sustituido por `var(--accent)` y radio de muestra por `var(--r-pill)`). Las reglas que requieren página parseada siguen pendientes de validación visual manual en la ventana nativa; el marcado y los tokens se reutilizan del sistema existente.

## Referencias

- Producto y decisiones técnicas: [`DATA/DATA.md`](DATA/DATA.md).
- Muestras PES de investigación: `DATA/samples/` (no se modifican; fuera del alcance de la Fase 1.2).
- Tauri Dialog: <https://v2.tauri.app/plugin/dialog/>
- Tauri Commands: <https://v2.tauri.app/develop/calling-rust/>
- `image`: <https://docs.rs/image/latest/image/>
- `libimgquant`: <https://docs.rs/libimgquant/latest/libimgquant/>
- `vtracer` 1.0: <https://docs.rs/vtracer/latest/vtracer/>
- `clipper2-rust` 2.0: <https://docs.rs/clipper2-rust/latest/clipper2_rust/>


