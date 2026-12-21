# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Personas que preparan diseños para bordar en máquinas Brother (PE460L y BP1430L) sin conocer los algoritmos de digitalización. Trabajan localmente en Windows 10/11, a menudo con logotipos, textos o ilustraciones propias, y necesitan controles comprensibles sin perder capacidad de ajuste profesional.

## Product Purpose

Simple Stitch es una aplicación de escritorio local para preparar imágenes y convertirlas, en etapas posteriores, en diseños de bordado. La Fase 1.2 cubre la ventana de inicio, la creación de un proyecto mediante importación de imagen (PNG, JPG/JPEG, WebP estático), el procesamiento no destructivo de la imagen (fondo exterior, selección de regiones interiores, goma, restauración, herramienta Lazo para eliminar varios colores exactos de la paleta o unir un color de origen en otro de destino solo dentro de una selección libre, deshacer/rehacer compartido, zoom/pan, reducción de colores con recuentos por color, brillo/contraste/saturación, ruido, definición de bordes, indicador visible de procesamiento bajo el canvas y comparación original/resultado) y la selección de área de bastidor con favoritos persistentes. El orden del flujo es Imagen → Procesamiento → Bastidor, sin paso de selección de máquina.

Éxito de esta etapa: el usuario puede importar un logotipo plano con letras O, A, B o R, eliminar el fondo exterior y las regiones interiores que decida, encerrar una zona con el lazo, eliminar varios colores de la paleta simultáneamente dentro de ella o convertir un color de origen en otro de destino exacto sin tocar sus apariciones fuera, corregir imperfecciones con goma y restauración, reducir a dos o tres colores, ver recuentos reales por color y una vista previa fiel a la paleta, reconocer cuándo la aplicación está procesando, deshacer/rehacer y elegir un bastidor, todo sin modificar el original ni perder ediciones al cambiar ajustes.

## Positioning

Herramienta local de digitalización asistida: reduce decisiones innecesarias (no obliga a escoger máquina), mantiene el original inmutable y procesa toda la imagen en Rust dentro del equipo, sin servicios cloud.

## Operating Context

- Aplicación Tauri 2 de una sola ventana en Windows 10/11.
- Máquinas objetivo: Brother Innov-is PE460L y Brother Innov-is BP1430L.
- Las dimensiones de diseño y bastidor se expresan en milímetros; los píxeles pertenecen solo al dominio de imagen.
- El catálogo representa áreas de bordado utilizables documentadas por Brother, con compatibilidad y notas como metadato; nunca se inventa compatibilidad no documentada.
- Vectorización, edición de contornos, generación de puntadas y exportación PES pertenecen a etapas posteriores y no deben presentarse como implementadas.

## Capabilities and Constraints

Implementado en esta entrega (fuente: `DATA/DATA.md` y el prompt de Fase 1):

- Ventana principal con navegación Inicio / Nuevo proyecto e identidad Simple Stitch.
- Flujo progresivo: importar imagen → procesar imagen → elegir bastidor, en la misma ventana.
- Catálogo de áreas: 20 × 60, 30 × 50, 40 × 30, 100 × 100, 130 × 180 y 160 × 260 mm. No se ofrecen 170 × 100 mm como área continua ni 360 × 360 mm.
- Favoritos de bastidores persistentes localmente, siempre mostrados primero; el resto mantiene orden estable.
- Procesamiento de imagen real en Rust con pipeline determinista: decodificación RGBA, fondo exterior por flood fill desde bordes, selección de regiones interiores por semilla y tolerancia, máscara editable con goma y restauración, herramienta Lazo con eliminación simultánea de varios colores exactos de la paleta o unión dirigida de un color en otro dentro del polígono, historial cronológico compartido (deltas de máscara y operaciones semánticas de color como pasos atómicos), ajustes tonales, reducción de ruido, definición de bordes, cuantización con paleta y recuentos reales por color, y preview fiel a la paleta.
- Visor en canvas con zoom (rueda y controles), pan, ajuste a ventana, porcentaje visible, pincel escalado a coordenadas reales, contorno/relleno discreto del lazo, comparación sincronizada original/resultado con tablero de transparencia e indicador indeterminado «Procesando imagen…» debajo del canvas mientras la solicitud vigente actualiza el resultado.
- Errores comprensibles en UI y notificaciones Sonner para operaciones relevantes.

Restricciones confirmadas:

- El archivo original nunca se modifica; los ajustes, la máscara y las operaciones locales de color operan sobre una copia derivada.
- La selección del lazo es temporal; las operaciones de color (eliminación múltiple y unión), la máscara y el historial viven en memoria de la sesión y todavía no se persisten con el proyecto.
- Las operaciones de color por lazo comparan RGBA exacto de la paleta y solo afectan píxeles dentro del polígono; no usan tolerancia difusa, promediado ni aproximación semántica. Una unión exige que origen y destino existan exactamente en la paleta base.
- El indicador de procesamiento deriva del estado real de la solicitud vigente, es indeterminado (sin porcentajes inventados), reserva su espacio y respeta `prefers-reduced-motion`.
- No se asume DPI físico ni márgenes de seguridad universales.
- No se añaden backend remoto, Supabase, Firebase ni servicios cloud.
- No se añaden React Konva, Redux, Axios, TanStack Query ni una biblioteca de componentes global.
- No hay selección de máquina dentro del flujo.
- No se muestran botones o estados que aparenten funcionalidad inexistente.

Pendiente de etapas futuras: vectorización, edición vectorial de regiones, digitalización de puntadas, simulación y exportación PES 4.0.

## Brand Commitments

Identidad "Simple Stitch". El sistema visual vigente vive en `src/styles/base.css`, `src/styles/app-shell.css` y `src/styles/content-gutters.css`; es la fuente de verdad visual y no se sustituye por otro sistema en paralelo. La interfaz debe ser profesional, sobria, clara y orientada a tareas, sin gradientes decorativos, glassmorphism, sombras exageradas ni estética genérica de dashboard.

## Evidence on Hand

- `DATA/DATA.md`: decisiones de producto, arquitectura, catálogo de bastidores y límites técnicos.
- `DATA/samples/`: tres archivos PES reales de referencia (no se modifican; fuera del alcance de Fase 1).
- `src/styles/*.css`: tokens, shell y gutters existentes.
- No hay persistencia de proyectos guardados ni infraestructura de proyectos recientes; el empty state debe ser honesto.

## Product Principles

1. Resultado antes que parámetros: valores iniciales razonables y controles avanzados sin saturar.
2. Edición no destructiva: original inmutable, ajustes reversibles y correcciones manuales (regiones, goma, restauración, eliminación múltiple y unión de color por lazo) que sobreviven a los cambios de ajustes y se pueden deshacer/rehacer como operaciones atómicas.
3. Previsualización fiable: comparación real original/resultado con el mismo encuadre; con cuantización, la preview conserva solo los colores de la paleta y la paleta muestra recuentos reales.
4. Unidades físicas claras: milímetros para diseño y bastidor; píxeles solo para imagen.
5. Operaciones verificables: cada transformación importante tiene pruebas y comportamiento determinista.
6. Compatibilidad demostrada: la compatibilidad no documentada se marca como no confirmada.

## Accessibility & Inclusion

- Contraste legible y estados de foco visibles.
- No depender solo del color para comunicar estado.
- Sliders y campos con etiquetas y valores accesibles.
- Controles de icono con `aria-label`/tooltip.
- Estados de selección (colores, roles origen/destino) comunicados con `aria-pressed`, texto y forma además del color.
- Animaciones discretas con alternativa para `prefers-reduced-motion`.
- Diálogos y selectores operables por teclado.
- UI usable en tamaños de ventana razonables sin alturas fijas que recorten contenido.

