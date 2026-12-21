# Simple Stitch

Aplicación de escritorio local para Windows 10/11 que prepara imágenes destinadas a bordado en máquinas Brother **Innov-is PE460L** y **BP1430L**. Esta entrega cubre la ventana de inicio, la creación de un proyecto mediante importación de imagen, el procesamiento no destructivo de la imagen y la selección de un área de bastidor con favoritos persistentes.

> **Fuente de verdad del producto y la arquitectura:** [`DATA/DATA.md`](DATA/DATA.md). Este README describe exactamente lo implementado en la Fase 1.1 y distingue lo planificado.

## Estado actual

### Implementado (Fase 1.1)

- Ventana Tauri 2 de una sola ventana con shell propio (sidebar Simple Stitch, Inicio y Nuevo proyecto).
- Rutas internas con React Router (`HashRouter`): `/`, `/nuevo-proyecto/imagen`, `/nuevo-proyecto/procesamiento`, `/nuevo-proyecto/bastidor`. La antigua ruta de preparación no existe.
- Importación mediante diálogo nativo de Tauri: PNG, JPG/JPEG y WebP estático; validación de extensión, formato real por contenido, tamaño, dimensiones y decodificación en Rust.
- Metadatos de la imagen: nombre, tipo detectado, dimensiones en píxeles, tamaño y detección de canal alfa/transparencia.
- Procesamiento real en Rust sobre una copia derivada con original inmutable:
  - fondo exterior por flood fill 4-conexo desde bordes;
  - selección de regiones interiores (O, A, B, R…) por semilla y tolerancia, acumulable y con historial;
  - goma y restauración sobre una máscara editable a resolución completa;
  - deshacer y rehacer por deltas de píxeles;
  - brillo/contraste/saturación, reducción de ruido, definición de bordes y cuantización;
  - vista previa fiel a la paleta cuando hay cuantización (sin colores interpolados).
- Visor con zoom (rueda y controles, anclado al cursor), pan, ajuste a ventana, indicador de porcentaje y pincel escalado a coordenadas reales.
- Comparación sincronizada original/resultado (divisor deslizable, asa arrastrable, alternancia rápida y tablero de transparencia).
- Catálogo de áreas de bastidor con compatibilidad documentada/no confirmada como metadato, sin paso de selección de máquina.
- Favoritos persistentes en `localStorage`, siempre mostrados primero; el resto conserva orden estable.
- Colocación inicial proporcional y centrada dentro del área útil; edición de ancho o alto final conservando proporción; aviso si el diseño supera el área.
- Notificaciones Sonner para importación, muestreo y avisos; errores de procesamiento inline con reintento.
- Pruebas unitarias de Rust y de frontend, y documentación del sistema visual con Impeccable.

### Planificado (no implementado)

- Vectorización (VTracer), edición de contornos/regiones vectoriales y operaciones booleanas.
- Generación de puntadas (Tatami, Satin, underlay, pull compensation, secuenciación) y simulación de bordado.
- Lectura/escritura PES/PEC y exportación PES 4.0.
- Persistencia de proyectos (incluida la máscara de edición) y sección de proyectos recientes (hoy es un empty state honesto).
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
| Motor | Rust (edition 2024), `image` 0.25, `libimgquant` 3.0, `thiserror` 2 |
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
    UI[React UI<br/>pages + features] --> STORE[Zustand stores<br/>projectStore / hoopFavoritesStore]
    UI --> ROUTER[React Router<br/>HashRouter]
    STORE --> SERVICES[Frontend services<br/>imageService / fileDialogService / previewUrl]
    UI --> DIALOG[Tauri Dialog plugin<br/>selector nativo]
    SERVICES --> IPC[Tauri invoke]
    IPC --> COMMANDS[Tauri commands<br/>inspect / process / sample / region / stroke / undo / redo / release]
    COMMANDS --> CORE[Rust image_processing<br/>módulos puros]
    CORE --> LIBS[image + libimgquant]
    CORE --> STOREIMG[ImageStore en memoria<br/>original + máscara + historial + previews PNG]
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
| `src/features/new-project/NewProjectLayout.tsx`, `steps.ts`, `new-project.css` | Flujo progresivo de tres pasos (Imagen → Procesamiento → Bastidor) sin paso de máquina; rutas habilitadas según estado. |
| `src/features/image-import/ImportStepPage.tsx` + `import.css` | Selección nativa, cancelación normal, estados de análisis/error, metadatos y vista previa del original. |
| `src/features/hoop-selection/HoopStepPage.tsx`, `HoopPreview.tsx`, `DimensionField.tsx`, `hoop.css` | Catálogo con favoritos, vista proporcional del área útil, ajuste ancho/alto con proporción y aviso de desbordamiento. |
| `src/features/image-processing/ProcessingStepPage.tsx` | Editor de procesamiento: cabecera, herramientas (Mover, Región, Goma, Restaurar), tamaño de pincel, deshacer/rehacer, pestañas de ajustes, muestreo de color y acciones de reinicio. |
| `src/features/image-processing/PreviewCompare.tsx` | Visor en canvas: comparador original/resultado, divisor con asa, zoom/pan, coordenadas normalizadas, pincel visual y trazos provisionales agrupados. |
| `src/features/image-processing/panels/*.tsx` | Paneles Fondo (exterior y selección de regiones), Color, Tono y Detalle con controles reales conectados a los ajustes tipados. |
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
| `src-tauri/src/lib.rs` | Registra `ImageStore`, plugins de diálogo/opener, protocolo local `stitch` y los ocho comandos Tauri. |
| `src-tauri/src/commands/image_commands.rs` | Adaptadores asíncronos finos: validan/delegan en el motor, registran metadatos técnicos (formato, dimensiones, duración, píxeles cambiados, códigos de error; nunca contenido de imagen ni rutas) y devuelven DTOs. |
| `src-tauri/src/commands/preview_protocol.rs` | Sirve únicamente previews PNG en memoria para `/preview/{sourceId}/{original|result}` con `Cache-Control: no-store`; no acepta rutas del sistema de archivos. |
| `src-tauri/src/models/image_dto.rs`, `error_dto.rs` | DTOs serializables en `camelCase` (incluidos `EditResultDto` y `NormalizedPointDto`) y error estructurado `{ code, message }`. |
| `src-tauri/src/image_processing/error.rs` | Errores tipados con `thiserror` y códigos estables (`decode_failed`, `file_too_large`, `extension_mismatch`, `invalid_edit`, etc.). |
| `src-tauri/src/image_processing/decode.rs` | Valida extensión, tamaño (64 MB), formato real por cabecera, dimensiones (4096 px/lado, 12 MP) y decodifica a RGBA8 detectando canal alfa y píxeles transparentes. |
| `src-tauri/src/image_processing/color.rs` | Distancia de color ponderada por canal (tipo redmean, 0..255) y umbral de tolerancia. |
| `src-tauri/src/image_processing/background.rs` | `flood_fill_from` 4-conexo compartido; eliminación de fondo exterior desde los bordes y muestreo de color en coordenadas normalizadas. |
| `src-tauri/src/image_processing/mask.rs` | `CorrectionMask` editable (sin corrección / borrar / restaurar), selección de región conectada por semilla y tolerancia, y aplicación no destructiva sobre la copia. |
| `src-tauri/src/image_processing/edits.rs` | Rasterización determinista de trazos circulares y `EditHistory` por deltas (`PixelChange`), con deshacer/rehacer y descarte de la rama de rehacer. |
| `src-tauri/src/image_processing/adjustments.rs` | Brillo, contraste y saturación sobre RGB conservando alfa. |
| `src-tauri/src/image_processing/noise.rs` | Reducción de ruido por mediana 3×3 selectiva (suave/medio) o doble pasada completa (fuerte). |
| `src-tauri/src/image_processing/edges.rs` | Máscara de enfoque 3×3 moderada (unsharp mask) sin halos de transparencia. |
| `src-tauri/src/image_processing/quantize.rs` | Cuantización RGBA con `libimgquant` (sin dithering por defecto), reconstrucción y paleta limitada a los colores visibles que realmente aparecen en el resultado. |
| `src-tauri/src/image_processing/preview.rs` | Cálculo determinista de dimensiones de preview (máx. 1024 px de lado mayor), reescalado suave o por vecino más cercano (cuantizado) y codificación PNG. |
| `src-tauri/src/image_processing/pipeline.rs` | Contrato `ImageProcessingSettings`, validación de rangos, imagen base (fondo exterior + máscara) y pipeline determinista. |
| `src-tauri/src/image_processing/session.rs` | `ImageStore`: original inmutable, máscara e historial por imagen, previews en memoria; rechaza actualizaciones con `requestId` obsoleto. |

## Flujo de la Fase 1.1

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
    G --> H[Máscara editable + historial + previews en Rust]
    H --> I[Zoom, pan y comparación Original / Resultado]
    I --> J[Elegir área de bastidor]
    J --> K[Ajuste proporcional y aviso de desbordamiento]
    K --> L[Ajustes y ediciones conservados durante la sesión]
```

## Comunicación React ↔ Tauri ↔ Rust

Comandos registrados (los argumentos viajan en `camelCase`; los structs usan `#[serde(rename_all = "camelCase")]`):

| Comando | Entrada | Salida | Notas |
|---|---|---|---|
| `inspect_image` | `{ path }` | `ImageSourceDto` | Ruta procedente del diálogo nativo; valida y guarda el original en memoria. Devuelve `sourceId`, metadatos y tamaño de preview. |
| `process_image` | `{ sourceId, settings, requestId }` | `ProcessResultDto` | Procesa la copia derivada con la máscara y actualiza la preview si `requestId` es el más reciente; devuelve `applied`, `revision`, `palette`, `colorCount`, `hasTransparency`. |
| `sample_image_color` | `{ sourceId, normalizedX, normalizedY }` | `SampledColorDto` | Muestrea el píxel de la imagen original en coordenadas 0..1. |
| `select_region` | `{ sourceId, normalizedX, normalizedY, settings }` | `EditResultDto` | Elimina la región conectada visible bajo el clic sobre la imagen base (fondo exterior + máscara) usando el color de la semilla y `settings.background.tolerance`; acumula y registra en el historial. |
| `apply_edit_stroke` | `{ sourceId, tool, brushSize, points }` | `EditResultDto` | Aplica un trazo agrupado de `erase` o `restore`; `brushSize` en píxeles originales y `points` normalizados 0..1. |
| `undo_edit` / `redo_edit` | `{ sourceId }` | `EditResultDto` | Deshace o rehace la última operación de máscara por deltas. `EditResultDto` incluye `changedPixels`, `canUndo`, `canRedo`. |
| `release_image` | `{ sourceId }` | — | Libera la memoria de una imagen (original, máscara, historial y previews) al reemplazarla o quitarla. |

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
| 7 | Cuantización | Al final, si está activa: `libimgquant` 3.0 con máximo de colores y dithering opcional (0 por defecto). Se reconstruye la imagen desde paleta/índices, los píxeles originalmente transparentes se fuerzan a alfa 0. La paleta expuesta y `colorCount` son exactamente los colores visibles distintos presentes en el resultado a resolución completa. |
| 8 | Preview reducida | `build_preview_with`: lado mayor ≤ 1024 px con proporción conservada y PNG con compresión rápida. Sin cuantización usa interpolación triangular; con cuantización usa vecino más cercano para copiar píxeles reales con su alfa y no introducir colores ajenos a la paleta. La misma función de dimensiones se usa para original y resultado, así que comparten encuadre. |

Estados de la UI: los sliders actualizan el estado inmediatamente y `usePreviewRunner` agrupa peticiones con 220 ms de debounce; el primer resultado al entrar en el editor se solicita sin espera. `Restablecer` por sección o global devuelve los valores neutros de los ajustes y regenera el resultado sin borrar la máscara ni el historial de ediciones.

### Máscara, regiones, goma e historial

- **Fondo exterior** y **selección de regiones** son modalidades separadas. La segunda se activa desde el panel Fondo o con la herramienta Región del visor.
- La selección de región calcula un flood fill 4-conexo desde el píxel pulsado sobre la **imagen base visible** (original con fondo exterior y máscara ya aplicados). El color de referencia es el de la semilla y la tolerancia es `settings.background.tolerance`; solo se incluyen píxeles con alfa > 0 dentro del umbral. Los píxeles transparentes (originales, eliminados o pintados con goma) no forman parte de la región ni sirven de puente, de modo que la selección no atraviesa contornos ni zonas ya eliminadas. Los bordes antialias solo se eliminan si su distancia de color entra en la tolerancia elegida.
- Cada selección escribe `EDIT_ERASE` y se acumula: las selecciones previas se conservan. Hacer clic sobre una zona ya transparente no añade historial.
- **Goma** pinta `EDIT_ERASE` con un pincel circular de diámetro ajustable en píxeles de la imagen original (1–200 en UI, máximo 256 en motor). **Restaurar** pinta `EDIT_RESTORE` y recupera el píxel original exacto, incluida su transparencia original.
- Los puntos del trazo se dibujan de forma provisional en el canvas (goma con `destination-out`; restauración con una máscara temporal y la preview original) y se envían agrupados a Rust al soltar el puntero, con separación mínima de 0,5 px originales. Rust rasteriza los segmentos con distancia punto-centro ≤ radio, de forma determinista.
- **Historial**: `edits::EditHistory` guarda operaciones con deltas `PixelChange { index, before, after }`, sin copiar la imagen RGBA ni la máscara por trazo. Deshacer y rehacer aplican esos estados; una operación nueva tras deshacer descarta la rama de rehacer; los trazos sin cambios no se registran. La máscara se comparte por `Arc` y solo se clona si un procesado simultáneo mantiene una instantánea (`Arc::make_mut`).
- **Zoom y pan**: `src/utils/viewport.ts` concentra el encaje, el zoom anclado al cursor (rueda y botones, 100–800 % respecto al encuadre ajustado), los límites de desplazamiento y el mapeo puntero→imagen normalizada. El zoom solo cambia la transformación CSS del escenario: no modifica la resolución, no transfiere imágenes y no dispara procesamiento en Rust. El pan se realiza con la herramienta Mover o con el botón central del ratón; Ajustar vuelve al encuadre centrado. El diámetro visual del pincel y del trazo se deriva del ancho mostrado y de las dimensiones reales de la imagen.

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

No se añadieron `palette` (se usa una distancia RGB ponderada determinista y suficiente para la tolerancia de fondo), `fast_image_resize` (no se midió cuello de botella en previews), `tracing` (no hay pipeline de suscriptor; se registran metadatos técnicos y códigos de error por `stderr` sin contenido de imagen) ni `vtracer`, `clipper2-rust`, `rayon` o crates de bordado (fuera de alcance).

## Pruebas y criterios de calidad

Resultados obtenidos en este entorno:

| Comando | Resultado |
|---|---|
| `cd src-tauri && cargo test --lib` | **68 pruebas superadas**, 0 fallos. |
| `cd src-tauri && cargo fmt --check` | Código formateado (sin diferencias). |
| `cd src-tauri && cargo clippy --all-targets` | Sin advertencias. |
| `npm test` | **44 pruebas superadas** en 11 archivos (Vitest). |
| `npm run typecheck` | Sin errores de TypeScript. |
| `npm run build` | `tsc && vite build` correcto. |
| `impeccable.cmd detect src` | Resultado registrado al cierre de la fase (ver sección Impeccable). |

Cobertura de pruebas Rust (fixtures sintéticos, sin depender de archivos externos): decodificación PNG/JPEG/WebP con dimensiones y alfa; rechazo de bytes inválidos, extensión no admitida, contenido que no coincide con la extensión y desbordamiento de dimensiones/píxeles; original sin mutación; ajustes neutros idénticos; reinicio equivalente al original; eliminación de fondo conectado a bordes; conservación de zonas interiores desconectadas; tolerancia; muestreo de color; letras O, A, B y R con fondo exterior e interiores seleccionados por separado (incluida la acumulación de dos huecos de B y deshacer/rehacer); logotipos planos de dos y tres colores sobre fondo blanco y de color; tolerancias que no atraviesan el contorno oscuro y respetan antialias; regiones transparentes que no sirven de puente; goma y restauración recuperando exactamente los píxeles y el alfa originales; restauración tras eliminación exterior de un píxel semitransparente; correcciones que sobreviven a cambios de color, tono y detalle; trazos unitarios, segmentos sin huecos, validación y determinismo; historial por deltas con descarte de rama de rehacer; selección sobre exterior ya transparente sin añadir historial; brillo/contraste/saturación; ruido que elimina motas sin destruir bloques; nitidez con alfa intacto; cuantización con máximo de colores, paleta y recuento iguales a los colores reales del resultado; preview con vecino más cercano sin colores ajenos a la paleta y con transparencia conservada; determinismo del pipeline; rechazo de ajustes fuera de rango; actualización de preview con rechazo de peticiones obsoletas.

Cobertura frontend: catálogo de bastidores y compatibilidad; orden de favoritos; persistencia y rehidratación de favoritos; pasos Imagen → Procesamiento → Bastidor sin selección de máquina y sin ruta antigua; geometría de encaje y desbordamiento; formato de mm/cm; selector nativo (selección y cancelación); estado del proyecto (selección de bastidor, reinicio, petición de preview, descarte de respuestas obsoletas, errores, selección de región con tolerancia activa, trazos agrupados, deshacer/rehacer y limpieza de historial al importar); visor (canvas de resultado, comparador con etiquetas/recorte/rango, controles de zoom y porcentaje, pistas de herramienta, pincel, vista pixelada al conservar paleta); geometría del visor (encaje, zoom anclado al cursor, límites de pan, mapeo puntero→imagen con zoom y desplazamiento, escala del pincel); URLs de preview.

**Verificación de arranque nativo:** `npm run tauri dev` se ejecutó al cierre de la fase para comprobar que la ventana nativa compila y arranca con los nuevos comandos registrados; se cerró de forma controlada. Queda pendiente el recorrido interactivo completo con una imagen real (importar → procesar → bastidor) y `npm run tauri build`, ya que no es posible inspeccionar visualmente la ventana desde este entorno. Las comprobaciones de píxeles, máscara, paleta y coordenadas se cubren con las pruebas unitarias descritas.

## Limitaciones conocidas

- No hay persistencia de proyectos ni de proyectos recientes: ajustes, máscara, historial y vista de zoom se conservan solo durante la sesión de la aplicación.
- La orientación EXIF y los perfiles de color de entrada no se gestionan explícitamente (queda pendiente en `DATA.md`).
- El procesamiento trabaja a resolución original hasta 12 MP / 4096 px y sin SIMD; en imágenes grandes los filtros de mediana, la rasterización de trazos extensos o la reconstrucción de la imagen base al seleccionar una región pueden tardar; el debounce de 220 ms agrupa cambios de ajustes y los comandos son asíncronos.
- La eliminación de fondo es por color y conectividad 4-conexa; la selección de región usa semilla y tolerancia, no segmentación semántica de fondos complejos (fotografías, cabello o degradados amplios). Un contorno de color muy próximo al fondo puede requerir ajustar la tolerancia o retocar con goma/restauración.
- La máscara y el historial viven en memoria por imagen y no se exportan; el historial guarda deltas de píxeles sin límite explícito de pasos, por lo que sesiones muy largas de trazos ocupan memoria proporcional a los píxeles modificados.
- El zoom va de 100 % (encaje ajustado) a 800 % y es solo visual: la preview mantiene como máximo 1024 px de lado mayor, aunque la máscara y el procesado trabajan a resolución completa. El tamaño de pincel se expresa en píxeles de la imagen original.
- La preview cuantizada usa vecino más cercano para no introducir colores ajenos a la paleta; al reducir mucho una imagen pueden perderse detalles de 1 px en la vista previa aunque el resultado completo los conserve. El visor desactiva la interpolación CSS en ese modo.
- El protocolo local `stitch://` se sirve como `http://stitch.localhost` en Windows; el objetivo de la fase es Windows 10/11 y no se validó en macOS/Linux.
- `src/styles/base.css` importa Albert Sans desde Google Fonts; sin conexión se usa la pila de respaldo del sistema.
- Vectorización, contornos editables, puntadas, simulación y exportación PES no existen todavía y no se presentan como implementados.

## Impeccable y sistema visual

- `PRODUCT.md`: verdad de producto actualizada a la Fase 1.1 (flujo Imagen → Procesamiento → Bastidor, capacidades, restricciones y principios).
- `DESIGN.md` y `.impeccable/design.json`: sistema visual real (tokens, tipografía, layout, componentes y reglas), con `--ink-4` en `#6b6b74` para contraste AA y textos auxiliares mínimos de 12 px. `DESIGN.md` documenta la barra de herramientas y el visor de la Fase 1.1.
- `.impeccable/config.json`: configuración local mínima.
- `.impeccable/surfaces/new-project-flow.md`: brief de superficie actualizado al flujo y editor actuales.
- Se reutilizaron `src/styles/base.css`, `app-shell.css` y `content-gutters.css` sin duplicar reglas ni crear un sistema paralelo; los estilos nuevos de herramientas, pincel, zoom y grupos del panel Fondo viven en `src/features/image-processing/processing.css` y usan los tokens existentes.
- El detector de Impeccable se ejecutó sobre `src` (51 archivos, 0 anti-patrones; avisos preexistentes en `hoop.css`, `main.tsx` y `base.css` fuera de esta tarea), sobre los archivos tocados de la Fase 1.1 (sin hallazgos) y sobre las páginas renderizadas de Inicio e Importación servidas por `vite preview` (salida limpia, código 0). Las reglas que requieren página parseada no pueden ejecutarse sobre la pantalla de Procesamiento sin una imagen importada en la ventana nativa; se revisó el marcado y los tokens en su lugar.

## Referencias

- Producto y decisiones técnicas: [`DATA/DATA.md`](DATA/DATA.md).
- Muestras PES de investigación: `DATA/samples/` (no se modifican; fuera del alcance de la Fase 1).
- Tauri Dialog: <https://v2.tauri.app/plugin/dialog/>
- Tauri Commands: <https://v2.tauri.app/develop/calling-rust/>
- `image`: <https://docs.rs/image/latest/image/>
- `libimgquant`: <https://docs.rs/libimgquant/latest/libimgquant/>


