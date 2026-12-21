---
name: Simple Stitch
description: Aplicación de escritorio local para preparar imágenes destinadas a bordado
colors:
  ink: "#18181b"
  ink-secondary: "#3f3f46"
  ink-tertiary: "#52525b"
  ink-muted: "#6b6b74"
  paper: "#f6f6f7"
  surface: "#ffffff"
  surface-sunken: "#f4f4f5"
  border: "#e5e5e8"
  border-strong: "#d4d4d8"
  accent: "#2563eb"
  accent-strong: "#1d4ed8"
  danger: "#b42318"
  success-ink: "#05603a"
typography:
  title:
    fontFamily: "Albert Sans, -apple-system, BlinkMacSystemFont, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "21px"
    fontWeight: 600
    lineHeight: 1.25
    letterSpacing: "-0.015em"
  heading:
    fontFamily: "Albert Sans, -apple-system, BlinkMacSystemFont, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "15px"
    fontWeight: 600
    lineHeight: 1.3
    letterSpacing: "-0.01em"
  body:
    fontFamily: "Albert Sans, -apple-system, BlinkMacSystemFont, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.5
  small:
    fontFamily: "Albert Sans, -apple-system, BlinkMacSystemFont, Segoe UI, Roboto, Helvetica, Arial, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.5
  mono:
    fontFamily: "ui-monospace, SFMono-Regular, SF Mono, Consolas, Liberation Mono, Menlo, monospace"
    fontSize: "12px"
rounded:
  sm: "6px"
  md: "8px"
  lg: "10px"
  pill: "4px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
  xxl: "24px"
  section: "32px"
components:
  button-primary:
    backgroundColor: "{colors.ink}"
    textColor: "#ffffff"
    rounded: "{rounded.md}"
    height: "36px"
    padding: "0 14px"
  button-secondary:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.md}"
    height: "36px"
    padding: "0 14px"
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.md}"
    height: "38px"
    padding: "0 10px"
  card:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.lg}"
  nav-item:
    backgroundColor: "{colors.surface-sunken}"
    textColor: "{colors.ink}"
    rounded: "{rounded.md}"
    height: "36px"
    padding: "0 10px"
  status-pill:
    backgroundColor: "{colors.surface-sunken}"
    textColor: "{colors.ink-tertiary}"
    rounded: "{rounded.pill}"
    height: "20px"
    padding: "0 7px"
---

# Design System: Simple Stitch

## Overview

**Creative North Star: "La mesa de trabajo sin adornos"**

Simple Stitch es una herramienta de escritorio para una tarea concreta: preparar una imagen antes de bordarla. La interfaz se comporta como una mesa de trabajo ordenada: superficies claras, bordes de 1 px, jerarquía por tamaño y peso, y controles que dicen exactamente qué hacen. No hay decoración que compita con la imagen ni métricas de escaparate.

El sistema visual vive en `src/styles/base.css` (tokens, tipografía, botones, campos, tarjetas, avisos), `src/styles/app-shell.css` (shell, navegación, encabezado de página) y `src/styles/content-gutters.css` (margen lateral fluido). Las pantallas de la Fase 1 extienden ese sistema con CSS propio por feature y reutilizan sus clases; no existe un segundo sistema paralelo.

**Key Characteristics:**
- Superficie neutra fría (`--paper` / `--surface`) con un único acento azul reservado a acción, selección y foco.
- Componentes planos delimitados por borde; la elevación se declara una sola vez.
- Tipografía Albert Sans en una escala fija y compacta (21 / 15 / 13 / 12 px).
- Densidad de herramienta: paneles organizados, etiquetas explícitas y valores visibles.
- Estados comunicados con texto, forma y `aria-*`, no solo con color.

## Colors

Paleta contenida: neutros fríos para superficies y tinta, un azul de acción y tres familias semánticas para señales.

### Primary
- **Azul de acción** (`#2563eb` / `#1d4ed8`): acción primaria, selección actual, foco y control del comparador.

### Neutral
- **Tinta principal** (`#18181b`): títulos, texto de botón primario, bordes de paso activo.
- **Tinta secundaria** (`#3f3f46`): cuerpo de texto y etiquetas.
- **Tinta terciaria** (`#52525b`): texto auxiliar y valores numéricos.
- **Tinta apagada** (`#6b6b74`): ayudas, notas y metadatos; ajustada para 4.88:1 sobre `--paper`.
- **Papel** (`#f6f6f7`): fondo de la aplicación.
- **Superficie** (`#ffffff`): tarjetas, sidebar, campos y controles.
- **Superficie hundida** (`#f4f4f5`): pestañas inactivas, botones suaves, fondos de control.
- **Borde** (`#e5e5e8`) y **borde fuerte** (`#d4d4d8`): separación de componentes y campos.

### Semantic
- **Error** (`#b42318`): mensajes de error, marco de desbordamiento.
- **Éxito** (`#05603a`): confirmación de importación y punto de estado local.
- **Aviso**: superficie `#fffaeb`, borde `#fedf89`, tinta `#93370d` (advertencia de tamaño de diseño).

**The One Blue Rule.** El azul solo aparece en acción primaria, selección actual, foco y el divisor del comparador; nunca como decoración de fondo ni en estados inactivos.

## Typography

**Body Font:** Albert Sans (respaldo: `-apple-system`, `Segoe UI`, Roboto, Helvetica, Arial). **Mono Font:** pila monoespaciada del sistema para valores hexadecimales.

### Hierarchy
- **Title** (600, 21 px, 1.25, -0.015em): título de página (`page-head__title`).
- **Heading** (600, 15 px, 1.3): título de sección, tarjeta y panel.
- **Body** (400, 13 px, 1.5): contenido general y controles.
- **Small** (400, 12 px, 1.5): ayudas, metadatos, notas y etiquetas de estado.
- **Mono** (400, 12 px): valores hexadecimales de muestra de color.

## Layout

- Shell de dos columnas: sidebar fijo de `248px` y contenido flexible; por debajo de `1023px` la sidebar se convierte en panel deslizante y aparece una barra superior de `52px`.
- Contenedor con gutter fluido `clamp(16px, 3vw + 10px, 70px)` y padding vertical de `26px` / `40px`.
- Encabezados de página con borde inferior y acciones a la derecha; las pantallas de flujo lo sustituyen por una barra de pasos.
- Rejillas de trabajo: importación `1.35fr / 0.65fr`; bastidor `1.25fr / 0.75fr`; procesamiento `1.5fr / 0.72fr`; vectorización `1.5fr / 0.78fr`. Colapsan a una columna en `1100px`, `1080px` y `900px` (vectorización en `1080px`).
- Ritmo de espaciado en múltiplos de 4 px (`4, 8, 12, 16, 20, 24, 32`).
- Sin alturas fijas que recorten contenido: los paneles crecen con su contenido y la vista previa limita su altura con `min(52vh, 460px)`.

## Elevation & Depth

La profundidad se resuelve con bordes de 1 px y capas tonales; las sombras son excepcionales.

- **Shadow Vocabulary:** `--shadow-menu: 0 8px 24px rgba(24, 24, 27, 0.1), 0 2px 6px rgba(24, 24, 27, 0.06)` para la sidebar deslizante y el asa del comparador (`0 2px 6px rgba(24,24,27,0.18)`).
- **Focus ring:** `0 0 0 3px rgba(37, 99, 235, 0.18)` junto a contorno de acento en campos y elementos seleccionados.
- Tarjetas y paneles no llevan sombra: borde `--line` sobre `--paper`.

## Shapes

- Radios: `6px` controles pequeños, `8px` botones/campos/filas, `10px` tarjetas y paneles, `4px` pills y etiquetas.
- Bordes de 1 px en tarjetas, campos y divisores; borde discontinuo solo para estados de desbordamiento o vacío.
- Iconografía lineal Lucide de 13–18 px, sin contenedores decorativos alrededor de títulos.
- El tablero de transparencia es un `conic-gradient` funcional, nunca un fondo decorativo de página.

## Components

**Buttons** — familia plana con altura de 36 px (`btn`): primario en tinta sólida, secundario con borde, fantasma sin fondo, peligro reservado para acciones destructivas. Estados hover/disabled/focus visibles; el texto del botón nombra la acción exacta.

**Inputs y selects** — altura 38 px, borde `--line-strong`, radio 8 px, foco con borde azul y anillo; etiqueta encima, ayuda debajo y error en `--danger`. Los sliders (`slider`) usan `accent-color: var(--accent)` y muestran el valor en un `output` con `tabular-nums`.

**Cards** — `card` es una superficie blanca con borde de 1 px y radio 10 px; nunca se anidan tarjetas dentro de tarjetas. Los estados vacíos usan `empty-state` centrado con icono en línea junto al título.

**Navigation** — sidebar `shell` con marca, dos enlaces (`Inicio`, `Nuevo proyecto`) y estado del motor local; enlaces con icono, altura 36 px y estado activo por superficie hundida y peso 600.

**Tabs de procesamiento** — pestañas `Fondo / Color / Tono / Detalle` sobre superficie hundida; la activa se conecta al cuerpo blanco del panel. Navegación con flechas y `aria-controls`/`aria-labelledby`. El panel Fondo separa las modalidades «Fondo exterior» y «Selección de regiones» en grupos con divisor de 1 px. El panel Color mantiene la paleta existente y agrupa debajo las operaciones de eliminación múltiple y unión mediante un selector de modo.

**Barra de herramientas del visor** — dos filas dentro de la tarjeta de previsualización: modo de vista (`Comparar / Resultado / Original`) y metadatos de la vista previa (dimensiones y transparencia cuando existe); debajo, herramientas en grupo segmentado (`Mover / Región / Lazo / Goma / Restaurar`), tamaño del pincel contextual en píxeles originales, acción contextual `Limpiar lazo` y botones icono de deshacer/rehacer con estados deshabilitados legibles. Los iconos Lucide de 14–15 px acompañan siempre a una etiqueta o `aria-label`.

**Visor de comparación** — escenario con tablero de transparencia y escena posicionada por el visor (zoom/pan). El resultado se dibuja en un canvas a resolución de vista previa y la original se superpone con `clip-path` en modo comparación; etiquetas `Original` y `Resultado`, asa circular sobre el divisor y rango accesible. Incluye controles de zoom superpuestos (`Alejar`, porcentaje, `Acercar`, `Ajustar`), pista contextual de la herramienta activa, círculo de pincel escalado al zoom para Goma/Restaurar y superposición SVG del lazo (relleno azul translúcido discreto y trazo azul; discontinuo mientras se dibuja). El tablero de transparencia es el único fondo del escenario.

**Indicador de procesamiento** — línea de estado inmediatamente debajo del canvas y dentro de `.preview-compare-wrap`: icono Lucide `LoaderCircle` de 15 px con rotación lineal discreta (0.9 s) y texto «Procesando imagen…» en 13 px/500 `--ink-2`. El contenedor `.preview-processing` reserva siempre `min-height: 24px` para no desplazar el comparador al aparecer o desaparecer, usa `role="status"`/`aria-live="polite"`, no muestra porcentajes y detiene la rotación con `prefers-reduced-motion: reduce`. Se controla con el estado real `isProcessing` del store; la barra superior no duplica el mensaje.

**Paleta y operaciones de color** — cada muestra es un botón de 24 px con `aria-pressed`, anillo azul de selección y recuento de píxeles en 12 px debajo. El bloque «Operación en el lazo» incluye un selector segmentado compacto `Eliminar colores / Unir colores` que muestra solo los controles del modo activo. En eliminación: contador «N colores seleccionados», botón fantasma `Limpiar selección` y acción explícita «Eliminar colores en selección». En unión: filas `Origen` y `Destino` con muestra + hex + recuento (o pistas para elegir el primer/segundo color), etiqueta «Origen»/«Destino» bajo las muestras seleccionadas, botón `Intercambiar` con icono `ArrowLeftRight`, `Limpiar selección` y acción explícita «Unir colores en selección». Una pista contextual explica el paso siguiente o por qué la acción está deshabilitada. Ningún clic sobre una muestra ejecuta la operación por sí solo.

**Vista de bastidor** — SVG proporcional que dibuja el área útil documentada y coloca la imagen centrada; si el diseño excede el área, el marco pasa a discontinuo en `--danger` y se añade aviso textual.

**Pantalla de vectorización (Fase 1.4)** — Reutiliza la estructura de trabajo del editor: cabecera con acciones `Volver al bastidor` y acción primaria `Vectorizar` / `Volver a vectorizar` (o `Vectorizando…` con `LoaderCircle`), avisos en banner para documento obsoleto (raster o diseño cambiados) y errores descartables. La tarjeta principal contiene una barra con selector segmentado `Vector / Raster / Superponer`, deshacer/rehacer con iconos `Undo2`/`Redo2` y metadatos de dimensiones y revisión; en modo superpuesto aparece una fila con `Opacidad del raster` (slider con valor visible). El escenario es un SVG nativo sobre superficie blanca con borde de 1 px: componentes rellenos con el color exacto de la paleta, contorno azul de selección con `vector-effect: non-scaling-stroke`, barra de escala en milímetros (esquina inferior izquierda), controles de zoom reutilizando el patrón del visor (esquina inferior derecha) y una pista contextual discreta en la esquina superior izquierda. En modo edición solo se muestran los nodos del componente seleccionado (rombo para esquina, círculo para curva suave) y sus manijas Bézier (línea fina azul y círculo pequeño); arrastrar es provisional y `Escape` cancela. El panel lateral agrupa tarjetas planas: `Entrada de vectorización` (raster, paleta, transparencia, diseño, bastidor, umbral de alfa y bloqueos), `Propiedades del vector` (paleta con muestra, hex y recuento; selección con área en mm², tamaño, nodos, huecos, límites compartidos, estado, acciones `Editar nodos` y `Eliminar componente`, y conversión esquina/curva suave) y `Calidad del resultado` (estadísticas reales, coincidencia raster con IoU mínimo y advertencias en el bloque de aviso existente). El indicador `Vectorizando imagen…` reserva espacio bajo el visor igual que en Procesamiento.

**Pills y badges** — `pill` base para categoría (`Pequeño / Estándar / Grande`); `compat-badge` con superficie y tinta semánticas (`documented`, `unverified`, `incompatible`) acompañadas siempre de texto.

## Do's and Don'ts

### Do:
- **Do** reutilizar los tokens y clases de `src/styles/base.css`, `app-shell.css` y `content-gutters.css` antes de crear estilos nuevos.
- **Do** mantener el azul (`#2563eb`) solo para acción primaria, selección actual, foco y comparador.
- **Do** mostrar valores numéricos en milímetros y su equivalencia en centímetros cuando se habla de bastidor o diseño.
- **Do** acompañar cada estado (error, aviso, éxito, transparencia, selección, rol origen/destino) con texto o forma además del color.
- **Do** mantener textos auxiliares en 12 px o más y contraste AA sobre `--paper` / `--surface`.
- **Do** ofrecer `prefers-reduced-motion` para animaciones funcionales como el indicador de procesamiento.

### Don't:
- **Don't** usar gradientes decorativos, glassmorphism, sombras amplias, tarjetas anidadas ni cifras decorativas.
- **Don't** añadir etiquetas tipo "eyebrow" sobre los títulos ni mosaicos de icono en tarjeta encima de encabezados.
- **Don't** crear un segundo sistema de tokens o duplicar reglas de los estilos de referencia en otro archivo.
- **Don't** reducir la opacidad del texto deshabilitado hasta perder el contraste legible.
- **Don't** presentar como implementadas la digitalización de puntadas, la simulación o la exportación PES (la vectorización y la edición básica de regiones/nodos sí lo están desde la Fase 1.4).

