# Surface brief — Flujo de nuevo proyecto y procesamiento de imagen

## Scope & mode

- Targets: `src/features/home`, `src/features/new-project`, `src/features/image-import`, `src/features/image-processing`, `src/features/hoop-selection`, `src/components/AppShell.tsx`.
- Mode: Operate.
- Audience: persona que prepara una imagen para bordar en Windows, en una sesión de escritorio concentrada.
- Job: importar PNG/JPG/WebP, elegir un área de bastidor sin seleccionar máquina y ajustar la imagen viendo el resultado real.

## Outcome & proof

- Tarea primaria: llegar de Inicio a una imagen preparada con ajustes reales y reversibles.
- La prueba está en la vista: comparación original/resultado con el mismo encuadre, checkerboard para transparencia, paleta y recuento reales tras cuantizar, y advertencia explícita si el diseño supera el área útil.

## Selected direction

- Sistema visual existente: tokens de `src/styles/base.css`, shell de `src/styles/app-shell.css` y gutters de `src/styles/content-gutters.css`. No se crea un sistema paralelo.
- Estructura: shell con sidebar fija (Inicio, Nuevo proyecto), contenedor con gutter fluido, encabezados de página (`page-head`) y tarjetas planas con borde de 1 px; sin sombras decorativas, sin gradientes, sin eyebrows ni rejillas de tarjetas genéricas.
- Foco del editor: la previsualización ocupa el área principal; los controles se agrupan en un panel lateral de pestañas (Fondo, Color, Tono, Detalle) con restablecimiento por sección y global.
- Firma de interacción: comparador deslizable original/resultado con alternancia instantánea y muestreo visual de color de fondo directamente sobre la imagen.

## Scope & boundaries

- Fidelidad: pantallas de producción completas para la Fase 1.
- No se muestran controles de máquina, proyectos guardados, vectorización, puntadas ni exportación PES.
- No se inventan dimensiones exteriores de bastidor ni DPI físico; solo se representa el área útil documentada.
- Se conservan los archivos de estilo de referencia sin duplicar sus reglas.

## States & ranges

- Inicio: sin proyectos recientes (empty state honesto).
- Importación: vacío, analizando, imagen válida con metadatos, cancelación sin error, error comprensible (corrupto, no compatible, demasiado grande).
- Procesamiento: cargando resultado inicial, procesando con indicador indeterminado «Procesando imagen…» debajo del canvas, error inline, herramientas Mover/Región/Lazo/Goma/Restaurar, tamaño de pincel, limpiar lazo, deshacer/rehacer habilitados según historial, zoom y pan con porcentaje, ajustes neutros, reducción de color con paleta y recuentos por color, selector de modo Eliminar colores / Unir colores, selección múltiple de muestras con contador y limpieza, roles Origen/Destino con intercambio, acciones explícitas «Eliminar colores en selección» y «Unir colores en selección» con estados deshabilitados, superposición del lazo, transparencia visible y comparación Original/Resultado.
- Bastidor: catálogo con favoritos primero, selección, ajuste de ancho/alto proporcional, advertencia de exceso.

## Constraints & open decisions

- Accesibilidad: foco visible, etiquetas y valores en sliders, estados no comunicados solo por color, teclado en pestañas y comparador.
- Responsive estructural: sidebar colapsable en ventanas estrechas; editor apilado cuando el ancho no permite dos columnas.
- Preview de Rust servida por protocolo local en memoria (`stitch://`), limitada a 1024 px de lado mayor; el frontend no recibe buffers ni acceso al sistema de archivos.

## Direction contract

- **THESIS:** La pantalla es una mesa de trabajo de escritorio: shell de sistema visual existente, una tarea por paso y la previsualización como protagonista del editor; rechaza el dashboard genérico con tarjetas y métricas decorativas.
- **OWN-WORLD:** Tokens de `base.css` (papel frío, superficies blancas con borde de 1 px, azul único de acción), tipografía Albert Sans compacta, iconografía lineal Lucide y paneles planos; reconocible sin contenido.
- **STORY:** El usuario entiende en segundos que primero importa una imagen real validada, después elige un área de bastidor documentada (sin máquina) y finalmente ajusta la imagen viendo la comparación real con el original.
- **FIRST VIEWPORT:** Cabecera de página con título y acción primaria a la derecha; debajo, la tarjeta de trabajo principal ocupa el ancho útil con el estado vacío o la previsualización; el panel de ajustes queda a la derecha en escritorio y se apila debajo en ventanas estrechas.
- **FORM:** Extensión de superficie dentro del mundo establecido (shell + tarjetas planas + panel lateral con pestañas); `seed: none (unavailable)`.
- **FINISH:** "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance"
