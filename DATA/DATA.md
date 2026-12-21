# Simple Stitch — DATA.md

> Documento de referencia del producto, decisiones de arquitectura e investigación técnica.
>
> **Estado:** base de producto y arquitectura aprobada para orientar la primera implementación.  
> **Fecha de revisión:** 20-12-2026.  
> **Plataforma inicial:** Windows 10/11 · Tauri 2 · React · Vite · TypeScript · Rust.  
> **Idioma de trabajo:** español.
>
> Este documento distingue entre hechos respaldados por documentación, datos aportados por el propietario, decisiones del proyecto e hipótesis pendientes de validar. No convertir una hipótesis en una especificación técnica sin evidencia.

---

## 1. Propósito del proyecto

Simple Stitch es una aplicación de escritorio local para preparar imágenes y convertirlas, en etapas posteriores, en diseños de bordado profesionales compatibles con máquinas Brother.

No se busca crear un conversor básico de imagen a PES ni un software técnico lleno de controles difíciles de entender. El objetivo es una herramienta de **digitalización asistida**:

- Automatizar las operaciones habituales con criterios consistentes.
- Mantener controles profesionales disponibles cuando el usuario los necesite.
- Ofrecer una interfaz clara para personas que no conocen los algoritmos de bordado.
- Permitir corregir resultados automáticos sin rehacer todo el trabajo.
- Procesar los archivos localmente, sin depender de servicios cloud.
- Mantener el documento de trabajo editable e independiente del formato de exportación.

La automatización debe reducir decisiones innecesarias, no ocultar errores ni prometer una calidad de bordado que todavía no se haya validado en tela.

### Principios del producto

1. **Resultado antes que parámetros:** presentar ajustes esenciales con valores iniciales razonables; los controles avanzados deben estar disponibles sin saturar la interfaz.
2. **Edición no destructiva:** nunca sobrescribir la imagen original. Los ajustes deben poder modificarse o restablecerse.
3. **Previsualización fiable:** mostrar una comparación real entre original y resultado procesado.
4. **Unidades físicas claras:** las dimensiones de diseño y bastidores se expresan en milímetros; los píxeles solo pertenecen al dominio de imagen.
5. **Operaciones verificables:** cada operación importante debe tener pruebas y resultados reproducibles.
6. **Compatibilidad demostrada:** un archivo no se considera compatible solo porque se haya escrito sin error; debe validarse con lectores independientes y las máquinas objetivo.
7. **Código mantenible:** separar interfaz, estado, comandos Tauri y lógica del motor Rust.

---

## 2. Alcance de la primera entrega

La primera entrega funcional comprende:

1. Ventana principal de inicio.
2. Creación de un nuevo proyecto mediante importación de imagen.
3. Selección de bastidor, sin solicitar al usuario que seleccione una máquina.
4. Catálogo de bastidores con posibilidad de marcar favoritos.
5. Ordenar favoritos al principio de la lista, conservando el resto del catálogo.
6. Procesamiento de imagen:
   - gestión/eliminación de fondo exterior;
   - selección de regiones interiores por semilla y tolerancia;
   - goma y restauración manuales sobre máscara editable;
   - herramienta Lazo para eliminar uno o varios colores exactos de la paleta o unir un color de origen en otro de destino solo dentro de una selección libre;
   - indicador visible de procesamiento debajo del canvas mientras la solicitud vigente está en curso;
   - deshacer y rehacer ediciones;
   - zoom y desplazamiento del visor;
   - reducción de colores;
   - brillo y contraste;
   - ajuste de saturación cuando aporte valor;
   - limpieza de ruido;
   - definición de bordes;
   - comparación original/resultado con el mismo encuadre.
7. Comunicación real React ↔ Rust para las operaciones de imagen.
8. Pruebas automatizadas de las transformaciones implementadas.
9. Documentación técnica y actualización del README.
10. Vectorización (Fase 1.4): vectorización del resultado final en memoria mediante VTracer como biblioteca (Cutout + Spline) con mapa de etiquetas exacto, documento vectorial tipado en milímetros con regiones, componentes, huecos, nodos y límites compartidos, validación topológica con Clipper2, comparación raster de ida y vuelta, editor SVG con selección, reasignación de color, eliminación de componentes y edición de nodos/manijas, historial vectorial propio y detección de documentos obsoletos.

### Fuera de alcance de esta entrega

No implementar todavía:

- Digitalización de puntadas: Tatami, Satin, underlay y pull compensation.
- Optimización de secuencia de puntadas y simulación de hilo/puntadas.
- Lectura o escritura PES/PEC y exportación a PES 4.0.
- Operaciones booleanas avanzadas de edición vectorial, simplificación manual de regiones y reparación geométrica guiada.
- Integración de hardware o comunicación con la bordadora.
- Sistema completo de proyectos recientes/guardados y persistencia del documento vectorial, salvo que ya exista una infraestructura adecuada y su incorporación sea pequeña, segura y esté justificada.

No mostrar controles que aparenten realizar funciones que aún no existen.

---

## 3. Hardware objetivo y catálogo de bastidores

Las máquinas objetivo del proyecto son:

- Brother Innov-is PE460L.
- Brother Innov-is BP1430L.

**Decisión de UX:** durante la creación del proyecto el usuario selecciona un bastidor, no una máquina. El catálogo puede conservar metadatos internos de compatibilidad y notas, pero no se debe introducir un paso obligatorio para elegir la máquina.

### 3.1 Datos respaldados por documentación Brother

#### Brother Innov-is PE460L

El manual oficial indica:

- Área máxima de bordado del patrón: **100 × 100 mm**.
- Bastidor pequeño: contempla áreas de bordado de **20 × 60 mm**, **30 × 50 mm** y **40 × 30 mm**.
- Brother también documenta un bastidor físico grande de **170 × 100 mm** (SA434), pero explica que la zona de bordado es de **100 × 100 mm**. Cambiando la posición del bastidor se pueden bordar secciones dentro del área física mayor sin volver a colocar la tela. Esto **no equivale a una única área continua de 170 × 100 mm**.
- El manual menciona soporte de archivos de bordado PES, PHC y DST.

Fuentes:
- Manual de instrucciones PE460L: https://www.brother.com.ar/-/media/brother/product-catalog-media/documents/2021/12/03/15/06/pe460l_manual-instrucciones.pdf
- Referencias relevantes del manual: sección de bastidores y áreas de bordado; sección de formatos admitidos y tamaño máximo del patrón.

#### Brother Innov-is BP1430L

La ficha oficial Brother indica:

- Área máxima de bordado: **160 × 260 mm**.
- Bastidores incluidos: **100 × 100 mm**, **130 × 180 mm** y **160 × 260 mm**.
- Lector de formato de matrices PES.
- Puerto USB.

Fuente:
- Ficha oficial BP1430L: https://www.brother.cl/-/media/brother/product-catalog-media/documents/2020/12/03/10/22/cl_bp1430l.pdf

### 3.2 Catálogo inicial propuesto

El catálogo debe representar el **área de bordado utilizable**, no confundir dimensiones físicas exteriores del bastidor con el área máxima del patrón.

| Preset de área | PE460L | BP1430L | Estado / nota |
|---|---:|---:|---|
| 20 × 60 mm | Documentado | No confirmado | Área de bordado del bastidor pequeño PE460L |
| 30 × 50 mm | Documentado | No confirmado | Área alternativa del bastidor pequeño PE460L |
| 40 × 30 mm | Documentado | No confirmado | Área alternativa del bastidor pequeño PE460L |
| 100 × 100 mm | Documentado | Incluido | Área común confirmada |
| 130 × 180 mm | No compatible como patrón continuo | Incluido | Confirmado para BP1430L |
| 160 × 260 mm | No compatible | Incluido | Máximo BP1430L |
| 170 × 100 mm | No ofrecer como área continua | No confirmado | Bastidor físico PE460L de reposicionamiento; no es área continua de bordado |

**No ofrecer 360 × 360 mm:** no corresponde a las dos máquinas objetivo.

La compatibilidad de un accesorio no documentado debe marcarse como pendiente, no inferirse por el tamaño. El propietario informa que ambas máquinas trabajan con archivos PES 4.0; se conserva como observación de uso real aportada por el propietario, pero la compatibilidad del exportador futuro deberá verificarse mediante archivos concretos y pruebas en ambas máquinas.

### 3.3 Datos del modelo de bastidor

Mantener el catálogo fuera de los componentes visuales. Un modelo de dominio puede incluir, como mínimo:

```ts
interface HoopPreset {
  id: string;
  name: string;
  widthMm: number;
  heightMm: number;
  category: "small" | "standard" | "large";
  compatibleModels: string[];
  compatibilityStatus: "documented" | "unverified";
  notes?: string;
}
```

Los favoritos son una preferencia del usuario, no una propiedad fija del bastidor. Gestionarlos por separado:

- El usuario puede marcar/desmarcar cualquier preset disponible.
- Todos los favoritos aparecen primero.
- El resto mantiene un orden estable y comprensible.
- La preferencia se conserva al cerrar y volver a abrir la aplicación.
- No duplicar el mismo bastidor para representarlo como favorito.
- No solicitar elegir la máquina para poder continuar.

En futuras etapas, el documento del proyecto guardará el ID y las dimensiones exactas del área seleccionada. Si se cambia el preset, se deberá comprobar nuevamente que el diseño cabe en el área.

### 3.4 Escalado y colocación

- Mantener la proporción original por defecto.
- Permitir ajustar ancho o alto final en unidades físicas.
- La otra dimensión debe calcularse automáticamente mientras se conserve la proporción.
- Centrar inicialmente el diseño dentro del área seleccionada.
- Mostrar el contorno del bastidor y el área útil.
- Advertir si el contenido excede los límites.
- No deformar una imagen silenciosamente.
- Los márgenes de seguridad deben ser explícitos y configurables; no afirmar un margen universal sin validarlo para cada bastidor.

---

## 4. Flujo funcional del producto

El flujo general a largo plazo es:

```mermaid
flowchart TD
    A[Inicio] --> B[Importar imagen]
    B --> C[Elegir bastidor]
    C --> D[Preparar imagen]
    D --> E[Vectorizar]
    E --> F[Corregir regiones]
    F --> G[Digitalizar puntadas]
    G --> H[Simular bordado]
    H --> I[Validar y exportar PES]
```

### Flujo implementado (Fase 1.4)

```mermaid
flowchart TD
    A[Inicio] --> B[Nuevo proyecto]
    B --> C[Seleccionar PNG/JPG/WebP]
    C --> D[Leer y validar imagen en Rust]
    D --> E[Procesar imagen]
    E --> F[Fondo exterior, regiones, goma, restauración, lazo de color, tono y detalle]
    F --> G[Comparar original y resultado con zoom y pan]
    G --> H[Seleccionar área de bastidor y tamaño del diseño]
    H --> I[Vectorizar el resultado final en memoria]
    I --> J[Documento vectorial validado en milímetros]
    J --> K[Comparar raster/vector y editar regiones, colores y nodos]
    K --> L[Conservar ajustes, ediciones raster e historial vectorial del proyecto]
```

El orden de la Fase 1.4 es **Imagen → Procesamiento → Bastidor → Vectorización**. La ruta antigua de preparación se retiró para no dejar navegación duplicada ni referencias incorrectas.

La vectorización usa el resultado final a resolución completa conservado por `ImageStore`, nunca la preview reducida ni una reimportación del archivo. La digitalización de puntadas sigue siendo una etapa posterior y no se presenta como implementada.

---

## 5. Procesamiento de imagen: especificación funcional

La imagen original es la fuente inmutable. El motor opera sobre una copia de trabajo derivada de la original, de un conjunto de ajustes y de una máscara editable de correcciones manuales (selección de regiones, goma y restauración).

### 5.1 Importación y validación

Formatos iniciales:

- PNG.
- JPEG/JPG.
- WebP estático.

Requisitos:

- Abrir el selector nativo de archivos de Windows mediante Tauri Dialog.
- Validar extensión y contenido real del archivo; no confiar únicamente en la extensión.
- Informar dimensiones originales en píxeles.
- Detectar si existe canal alfa/transparencia.
- Manejar imágenes corruptas, formatos no admitidos y archivos excesivamente grandes con errores comprensibles.
- No leer ni procesar rutas arbitrarias desde el frontend mediante APIs de Node. La apertura y decodificación deben pasar por el backend Rust y por rutas seleccionadas por el usuario.
- No sobrescribir el archivo de origen.
- El archivo original debe conservarse como fuente de todas las previsualizaciones y ajustes.

### 5.2 Fondo

Objetivo: permitir mantener o eliminar un fondo sin destruir zonas interiores que tengan el mismo color.

Comportamiento inicial recomendado:

- Mantener fondo original por defecto.
- Permitir activar/desactivar la eliminación.
- Seleccionar un color de referencia mediante muestreo de la imagen o una selección automática asistida.
- Ajustar tolerancia del color.
- Convertir a transparencia los píxeles conectados al borde de la imagen que coincidan con el color de fondo dentro de la tolerancia.
- Utilizar conectividad de regiones (flood fill desde bordes) para reducir el riesgo de eliminar zonas interiores desconectadas del fondo.
- Mostrar la transparencia sobre un patrón de tablero, no sobre blanco sólido.
- Permitir restablecer la operación.

#### 5.2.1 Selección de regiones interiores

El fondo exterior no elimina automáticamente los huecos interiores de letras como O, A, B o R. Se ofrece una modalidad diferenciada:

- Hacer clic sobre cualquier región visible de la imagen (incluidos huecos interiores cerrados) para eliminarla mediante flood fill desde la semilla y tolerancia de color.
- El color de referencia es el píxel pulsado; la tolerancia es la misma del panel Fondo.
- Se usa conectividad 4 y solo se atraviesan píxeles con alfa > 0 dentro de la tolerancia. Los píxeles transparentes (originales, eliminados o pintados con goma) no forman parte de la región ni sirven de puente, evitando que la selección atraviese contornos o zonas ya eliminadas.
- La región se calcula sobre la imagen base visible (fondo exterior y máscara ya aplicados); hacer clic sobre una zona ya transparente no añade historial.
- Cada selección se acumula en la máscara sin recuperar las eliminaciones anteriores.
- Los bordes antialias solo se eliminan si su color entra en la tolerancia elegida.
- El usuario decide qué huecos conservar o eliminar; no se eliminan todos automáticamente.

No prometer eliminación semántica perfecta de fondos complejos. Para fondos fotográficos o cabello/objetos complejos se necesitará una etapa futura con segmentación especializada, que debe evaluarse separadamente y no depender de un servicio cloud.

#### 5.2.2 Goma, restauración y máscara editable

- La máscara de correcciones vive en el motor Rust a resolución completa y es independiente de la imagen original.
- Estados por píxel: sin corrección, borrar (transparente) o restaurar.
- La goma pinta «borrar» con un pincel circular de tamaño ajustable (diámetro en píxeles de la imagen original) e indicador visual escalado al zoom.
- Restaurar pinta «restaurar» y recupera el píxel original exacto (RGB y alfa), incluida la transparencia original; no inventa colores ni aproxima píxeles.
- La máscara se combina con el fondo exterior y las ediciones manuales. Cambiar ajustes de color, tono o detalle no destruye las correcciones.
- Los trazos se agrupan en el frontend y se envían una vez por gesto; Rust rasteriza segmentos con pincel circular determinista.
- El visor muestra la transparencia sobre tablero y una previsualización provisional del trazo mientras se arrastra.
- Deshacer y rehacer cubren selecciones de región, trazos de goma y trazos de restauración. El historial almacena deltas de píxeles (índice, estado anterior y posterior), no copias completas de la imagen ni de la máscara; una operación nueva tras deshacer descarta la rama de rehacer.

#### 5.2.3 Eliminación múltiple y unión dirigida de colores dentro de un lazo

Permite limpiar bordes, detalles o componentes de uno o varios colores de la paleta únicamente dentro de una zona delimitada por el usuario, sin afectar otras apariciones de esos colores en el resto del diseño; además permite convertir los píxeles de un color de origen en otro color de destino exacto dentro de la misma zona.

- **Selección y modos:** herramienta Lazo independiente en el editor de Procesamiento. Se dibuja libremente con el puntero; al soltar se cierra el polígono. La selección activa se muestra con contorno y relleno discreto, se puede limpiar o sustituir por un lazo nuevo, y no genera historial por sí misma. Se conserva tras aplicar cualquier operación para poder seguir corrigiendo la misma zona. En la pestaña Color, un selector permite alternar entre «Eliminar colores» y «Unir colores»; cada modo muestra solo sus controles.
- **Coordenadas:** los puntos del lazo se capturan en el frontend y se envían una sola vez al ejecutar la acción, como polígono en coordenadas normalizadas 0..1. Se reutiliza la matemática de `viewport.ts`; el contorno visual coincide con la imagen en cualquier zoom, pan, tamaño de visor o dimensiones originales.
- **Integración con la paleta (eliminación):** cada muestra de la paleta se selecciona y deselecciona mediante clic, sin teclas modificadoras; las muestras seleccionadas se distinguen visualmente con anillo y `aria-pressed`. El panel indica cuántos colores están seleccionados y ofrece «Limpiar selección». La acción explícita «Eliminar colores en selección» permanece deshabilitada si no hay cuantización/paleta, lazo válido o algún color seleccionado. Hacer clic en una muestra no elimina nada por sí solo.
- **Integración con la paleta (unión):** el primer color seleccionado es el **origen** (se reemplazará) y el segundo el **destino** (se conservará). La interfaz muestra ambos roles con sus recuentos, marca las muestras y permite intercambiar la dirección. No se permite el mismo color como origen y destino. La acción «Unir colores en selección» permanece deshabilitada hasta tener lazo válido y dos colores distintos. El color de destino puede estar presente en otra zona del diseño; no es necesario que aparezca dentro del lazo, pero sí en la paleta base.
- **Regla de eliminación:** el motor recibe el polígono y las identidades RGBA exactas de todos los colores seleccionados. Recorre solo el rectángulo envolvente y considera píxeles cuyo centro cae dentro del polígono (regla par-impar; bordes y vértices incluidos). Solo vuelve transparentes los píxeles visibles cuyo RGBA coincide exactamente con alguno de esos colores; no usa tolerancia difusa ni aproxima colores parecidos y no altera píxeles ya transparentes. Toda la selección se ejecuta en una única operación atómica.
- **Regla de unión:** el motor reemplaza el RGBA exacto del origen por el RGBA exacto del destino en los píxeles visibles dentro del polígono. No promedia, interpola, mezcla ni genera un tercer color; no modifica píxeles transparentes ni colores distintos del origen. Exige que origen y destino existan exactamente en la paleta base; si falta alguno, no aplica una conversión aproximada ni introduce colores ajenos a la paleta.
- **Aislamiento espacial:** cada operación incluye su propio polígono; nunca modifica colores globalmente. Los demás colores dentro del lazo y las apariciones de los colores afectados fuera del lazo permanecen intactos.
- **Persistencia y reprocesado:** las operaciones se guardan de forma semántica y compacta como polígono normalizado + colores RGBA exactos (eliminación) o polígono + origen/destino RGBA exactos (unión), no como copias RGBA. El resultado cuantizado base se mantiene separado de las operaciones locales; al reprocesar por cambios de ajustes o de cuantización se reconstruye la base y se reaplican las operaciones activas en orden cronológico. Si un color exacto ya no existe en la nueva paleta, la eliminación no lo afecta y la unión no se aplica; las operaciones permanecen registradas para reaplicarse si esos colores exactos vuelven a producirse.
- **Paleta y recuentos:** tras cada operación se recalculan los colores visibles reales y sus recuentos de píxeles. Un color se conserva si sigue apareciendo en otra zona y se retira de la paleta únicamente cuando ya no tiene píxeles visibles. En una unión, el recuento del destino aumenta según los píxeles convertidos.
- **Historial:** cada eliminación múltiple o unión se integra en el mismo historial cronológico que goma, restauración y regiones como un único paso atómico, con operaciones semánticas compactas. Deshacer/rehacer revierte o reaplica la operación completa; una acción sin coincidencias no modifica la imagen ni añade historial.

### 5.3 Reducción de colores

Objetivo: simplificar la imagen para facilitar la futura vectorización y la selección de hilos.

Comportamiento:

- Activar/desactivar reducción.
- Elegir cantidad máxima de colores.
- Mostrar paleta resultante y recuento de colores.
- Preservar transparencia.
- No aplicar dithering por defecto: puede introducir ruido y numerosas regiones pequeñas perjudiciales para la vectorización.
- Si existe opción de dithering, tratarla como ajuste avanzado y explicar su efecto.
- Conservar siempre una opción para volver a la imagen original.
- La cuantización no debe confundir una región transparente con un color de hilo.

Candidato técnico: `libimgquant` (Rust), que trabaja con RGBA, produce paleta e índices, contempla alpha y tiene un perfil de diferencia de color basado en OKLab. Debe probarse con logos, degradados, imágenes transparentes y bordes antialias antes de adoptarlo definitivamente.

Implementación Fase 1.1: `libimgquant` 3.0 con dithering desactivado por defecto. La paleta expuesta y el recuento son exactamente los colores visibles distintos que aparecen en el resultado a resolución completa (no entradas sin uso). La vista previa cuantizada se reduce con vecino más cercano para copiar píxeles reales con su alfa y no introducir tonos intermedios por interpolación; el visor aplica `image-rendering: pixelated` en ese modo. El resultado procesado a resolución completa no se altera para corregir la preview.

Documentación: https://docs.rs/libimgquant/latest/libimgquant/

### 5.4 Brillo, contraste y saturación

Controles sencillos con valores de referencia claros y botón de restablecimiento individual/global.

- Brillo: ajustar luminosidad sin cambiar el tamaño ni la geometría de la imagen.
- Contraste: ampliar o reducir separación tonal.
- Saturación: ajustar intensidad cromática.
- Mantener valores originales al iniciar el flujo.
- Evitar cambios automáticos irreversibles.
- Usar rangos acotados y mostrar valores al usuario.

### 5.5 Ruido

Objetivo: reducir pequeñas variaciones de píxeles que luego pueden producir regiones vectoriales innecesarias.

- Ofrecer intensidad: desactivado, suave, medio y fuerte, o un control equivalente fácil de entender.
- Utilizar filtros conservadores que preserven contornos.
- Evaluar filtro mediana/denoise local y eliminación de componentes aislados cuando la representación lo permita.
- Evitar desenfoque global fuerte como solución general.
- No eliminar detalles pequeños intencionales.
- Permitir comparar el resultado y restablecer.

### 5.6 Definición de bordes / contornos

En esta etapa, “contornos” significa mejorar o controlar la definición de los bordes rasterizados, no editar contornos vectoriales.

- Permitir un ajuste moderado de nitidez.
- Evitar halos y sobreenfoque.
- No dibujar contornos vectoriales ni simplificar geometría todavía.
- La creación y edición real de contornos pertenece al módulo futuro de vectorización.

### 5.7 Comparación original / resultado

Requisito obligatorio:

- Vista antes/después sincronizada.
- Comparador deslizable o vista dividida.
- Posibilidad de alternar rápidamente entre original y resultado.
- Misma escala, posición y encuadre en ambas vistas.
- Transparencia representada correctamente.
- Mostrar una etiqueta clara de “Original” y “Resultado”.
- La previsualización puede ser reducida para mantener fluidez; nunca reducir ni reemplazar el original almacenado.
- Navegación del visor (Fase 1.1): zoom con rueda y controles visibles (100–800 % respecto al encuadre ajustado), anclado al cursor; pan cuando la imagen está ampliada; acción Ajustar; indicador de porcentaje. El zoom es solo visual y no modifica la resolución ni dispara procesamiento en Rust. El muestreo, la selección de región, los trazos y el tamaño visual del pincel usan coordenadas normalizadas de la imagen real y funcionan en cualquier nivel de zoom y desplazamiento.

### 5.8 Orden del pipeline

El pipeline es determinista y está documentado. Orden implementado en Fase 1.1:

1. Decodificar el archivo original a una representación RGBA de trabajo (copia derivada; original inmutable).
2. Determinar/eliminar el fondo exterior según muestra y tolerancia, manteniendo alpha.
3. Aplicar la máscara de correcciones: regiones seleccionadas y goma a transparente; restauración con los píxeles exactos de la original (incluida su transparencia).
4. Aplicar ajustes tonales (brillo, contraste y saturación).
5. Aplicar limpieza de ruido si se solicita.
6. Aplicar definición de bordes si se solicita.
7. Aplicar reducción de colores al final, si está activa, preservando alpha; se obtiene una base cuantizada separada de las eliminaciones locales.
8. Aplicar las operaciones selectivas de color por lazo activas (eliminación múltiple y unión dirigida; polígono normalizado + RGBA exactos) sobre una copia de la base cuantizada, en orden cronológico. Una unión solo se aplica si origen y destino existen exactamente en la paleta base. Si la reducción de colores está desactivada no hay paleta cuantizada y las operaciones se conservan sin aplicarse hasta reactivarla.
9. Recalcular la paleta visible real y el recuento de píxeles de cada color; retirar colores sin píxeles visibles.
10. Generar una previsualización reducida para la interfaz: reescalado suave sin cuantización y vecino más cercano con cuantización; mismas dimensiones y encuadre para original y resultado.

La máscara se aplica después del fondo exterior y antes de los ajustes para que cambiar color, tono o detalle nunca destruya las correcciones. Las operaciones de color por lazo (eliminación múltiple y unión) se aplican después de la cuantización y se conservan semánticamente para reaplicarse al reprocesar. El orden no debe variar de manera oculta y la imagen original nunca se modifica.

### 5.9 Estado de procesamiento

Mantener un objeto tipado de ajustes, por ejemplo:

```ts
interface ImageProcessingSettings {
  background: {
    enabled: boolean;
    sampleColor: { r: number; g: number; b: number } | null;
    tolerance: number;
  };
  colorReduction: {
    enabled: boolean;
    maxColors: number;
    dithering: boolean;
  };
  adjustments: {
    brightness: number;
    contrast: number;
    saturation: number;
    sharpness: number;
  };
  noiseReduction: "off" | "low" | "medium" | "high";
}
```

Los nombres y rangos finales se pueden ajustar durante la implementación, pero la semántica debe seguir siendo explícita y validada.

Evitar procesar todas las operaciones en cada movimiento de un control sin control de frecuencia. Debounce de previsualizaciones, ignorar respuestas antiguas cuando el usuario ya haya cambiado los parámetros y evitar bloquear la UI. Mientras la solicitud vigente se ejecuta, la interfaz muestra un indicador indeterminado visible debajo del canvas (icono de carga y texto «Procesando imagen…»), sin porcentajes inventados, con espacio reservado y respeto a `prefers-reduced-motion`; desaparece al completarse o fallar la solicitud vigente y las respuestas obsoletas no lo desactivan.

---

## 6. Arquitectura técnica

### 6.1 Stack principal

| Capa | Tecnología | Responsabilidad |
|---|---|---|
| Escritorio | Tauri 2 | Ventana nativa, acceso local controlado y puente frontend/backend |
| Frontend | React + TypeScript | UI, interacciones y previsualizaciones |
| Build frontend | Vite | Desarrollo y compilación |
| Navegación | React Router | Rutas de la SPA dentro de la ventana |
| Estado UI | Zustand | Estado del flujo, ajustes y preferencias |
| Notificaciones | Sonner | Toasts de éxito, error e información |
| Iconos | Lucide React | Iconografía consistente |
| Diálogos | Tauri Dialog | Selección nativa de archivos |
| Motor | Rust | Decodificación y procesamiento de imágenes; en el futuro vectorización, puntadas y formatos |
| Imagen editable | SVG nativo en etapas futuras | Geometría vectorial editable |
| Simulación de puntadas | Canvas 2D en etapa futura | Renderizado ligero de puntadas |

No agregar React Konva, Redux, Axios, TanStack Query ni una biblioteca visual global sin una necesidad demostrada. Para esta aplicación, React Router es suficiente para las rutas y no se requiere un router específico de Tauri.

### 6.2 Arquitectura por capas

```mermaid
flowchart TD
    UI[React UI] --> STORE[Zustand stores]
    UI --> ROUTER[React Router]
    STORE --> SERVICES[Frontend services]
    SERVICES --> IPC[Tauri invoke / Commands]
    IPC --> COMMANDS[Tauri commands]
    COMMANDS --> APP[Application services]
    APP --> IMAGE[Image processing core]
    IMAGE --> LIBS[image / libimgquant / palette]
    APP --> TYPES[Shared serializable DTOs]
    TYPES --> IPC
```

Responsabilidades:

- **Pages:** composición de pantallas y rutas.
- **Features:** componentes y lógica propia de una funcionalidad.
- **Stores:** estado de UI y preferencias; no duplicar datos calculables.
- **Services:** llamadas tipadas al backend y adaptación de errores.
- **Tauri commands:** entrada/salida, validación y delegación; no alojar algoritmos extensos.
- **Rust core:** lógica pura independiente de Tauri, testeable mediante pruebas unitarias.
- **Models/DTOs:** contratos serializables que cruzan el puente.

### 6.3 Organización objetivo

No crear toda esta estructura de golpe si la base existente ya tiene convenciones distintas. Adaptar sin duplicar:

```text
src/
  app/
    App.tsx
    router.tsx
  features/
    home/
    image-import/
    image-processing/
    hoop-selection/
  components/
  stores/
  services/
  types/
  styles/

src-tauri/
  src/
    commands/
    image_processing/
    models/
    lib.rs
    main.rs

docs/
  architecture/
  development/
```

### 6.4 Contratos y unidades

- Datos de imagen: píxeles y RGBA.
- Bastidor: dimensiones en milímetros.
- Escala de imagen: relación explícita entre px y mm; no asumir DPI físico si no está embebido y validado.
- Los objetos y puntadas futuros utilizarán coordenadas físicas normalizadas en mm.
- La conversión a unidades de formato PES/PEC solo ocurrirá en el módulo de exportación.
- No mezclar coordenadas de pantalla con coordenadas del documento.

---

## 7. Dependencias: selección y momento de incorporación

No instalar todo el roadmap al comenzar. Inspeccionar `package.json`, `Cargo.toml`, lockfiles y Tauri capabilities antes de cambiar dependencias. Instalar solo lo que falte.

### 7.1 Frontend

| Paquete | Uso | Decisión |
|---|---|---|
| `react-router` | Navegación | Conservar si ya está instalado |
| `zustand` | Estado compartido | Necesario para flujo/favoritos |
| `sonner` | Toasts | Instalar si falta |
| `lucide-react` | Iconos | Instalar si falta |
| `@tauri-apps/api` | Invoke y utilidades Tauri | Verificar |
| `@tauri-apps/plugin-dialog` | Diálogo nativo de imágenes | Verificar e instalar si falta |

Sonner ofrece notificaciones toast dentro de la aplicación; no son notificaciones push del sistema operativo. Debe existir un único `Toaster` global.

### 7.2 Rust: primera entrega

| Crate | Uso | Decisión |
|---|---|---|
| `image` | Decodificación/representación y operaciones básicas PNG/JPEG/WebP | Incorporar |
| `libimgquant` | Reducción de colores RGBA | Evaluar e incorporar si supera pruebas |
| `palette` | Espacios de color y tolerancia perceptual del fondo | Incorporar si se usa el muestreo perceptual |
| `serde` + derive | DTOs | Verificar/incorporar |
| `serde_json` | Persistencia/serialización JSON | Verificar/incorporar |
| `thiserror` | Errores tipados | Recomendado |
| `tracing` | Diagnóstico estructurado | Reutilizar si existe; agregar si hace falta |

`fast_image_resize` no es obligatorio inicialmente. Usar primero la capacidad de resize disponible en `image`; incorporar una biblioteca SIMD especializada solo después de medir que el redimensionamiento de previews es un cuello de botella.

`base64` solo será necesario si el contrato de preview elegido devuelve data URLs. Elegir la estrategia de transporte con cuidado; no añadirlo por anticipado.

### 7.3 Rust: etapas posteriores

| Crate / proyecto | Uso futuro | Estado |
|---|---|---|
| `vtracer` | Vectorización raster → SVG | **Incorporado en Fase 1.4** (1.0.0, biblioteca, Cutout + Spline con frontend categórico propio) |
| `clipper2-rust` | Booleanas, offset, simplificación y geometría | **Incorporado en Fase 1.4** (2.0.4, validación geométrica y áreas con enteros de 64 bits) |
| `rayon` | Paralelismo de operaciones CPU-bound | Solo tras profiling; no incorporado |
| `fast_image_resize` | Resize SIMD | Solo tras medir necesidad; no incorporado |
| `oxideav-embroidery` | Lectura/decodificación PEC/PES y referencia | Experimental; no asumir exportación PES 4.0 completa |
| `EmbroideryCraft` | Estudio de algoritmos de puntadas | Referencia de investigación; no incorporar como dependencia |

Fuentes:
- VTracer: https://docs.rs/vtracer/latest/vtracer/
- Clipper2 Rust: https://docs.rs/clipper2-rust/latest/clipper2_rust/
- image: https://docs.rs/image/latest/image/
- fast_image_resize: https://docs.rs/fast_image_resize/latest/fast_image_resize/
- palette: https://docs.rs/palette/latest/palette/
- libimgquant: https://docs.rs/libimgquant/latest/libimgquant/
- oxideav-embroidery: https://docs.rs/oxideav-embroidery/0.0.4/
- EmbroideryCraft: https://github.com/fcroisetiere/embroiderycraft

### 7.4 Criterio obligatorio antes de agregar una dependencia

Verificar:

- Actividad/mantenimiento y versión disponible.
- Compatibilidad con la versión estable de Rust del proyecto.
- MSRV declarado.
- Licencia y dependencias transitivas.
- API real y capacidad necesaria.
- Tamaño/impacto de compilación.
- Pruebas con fixtures del proyecto.
- Alternativa ya existente en el stack.

No fijar versiones desde memoria; usar la versión compatible actual y registrar el motivo.

---

## 8. Vectorización (implementada en Fase 1.4)

La vectorización parte del resultado final en memoria de `ImageStore` a resolución completa y con la paleta real del procesamiento. Nunca reimporta el archivo ni usa la preview reducida.

### 8.1 VTracer

VTracer 1.0 se usa como biblioteca Rust (sin proceso externo). La arquitectura por etapas (segmentación, ajuste de curvas, ajuste de color y optimización de salida) se aprovecha así:

- Frontend categórico propio que implementa el trait público `Frontend`: una capa por color visible con su máscara exacta y su RGB real. No hay reclustering ni cuantización adicional.
- `Hierarchical::Cutout` (mosaico sin costuras) + `FitMode::Spline` como modo principal; `Pixel` y `Polygon` quedan disponibles para pruebas y validación exacta.
- `color_precision = 8`, `layer_difference = 0`, `filter_speckle = 0`, `max_colors = None`, paleta automática vacía, fitters de color sustituidos por `Identity` y optimizadores desactivados para conservar colores y coordenadas exactas.
- Detección de esquinas con `corner_threshold = 60°`, curvas con `length_threshold = 4 px`, `splice_threshold = 45°` y simplificación `1.5 px` (desactivable). La salida se valida: un color ajeno a la paleta se rechaza.

Documentación: https://docs.rs/vtracer/latest/vtracer/

### 8.2 Geometría y booleanas

`clipper2-rust` 2.0.4 se usa con enteros de 64 bits a 1.000.000 unidades por milímetro (con validación de finitud, rango y desbordamiento) para:

- Detectar autointersecciones comparando el área firmada de la unión de los anillos de un componente con su área neta.
- Comprobar huecos dentro del contorno exterior y calcular anidamiento entre componentes.
- Ofrecer simplificación poligonal con presupuesto físico (la simplificación principal ocurre en las curvas Bézier de VTracer para no deformar dos veces).
- Mantener disponibles `PolyTree` y operaciones booleanas para fases posteriores (offsets, preparación de relleno).

No se une indiscriminadamente un mismo color: las islas independientes siguen siendo componentes separados. No eliminar automáticamente todas las superposiciones: algunas son intencionales en digitalización.

Documentación: https://docs.rs/clipper2-rust/latest/clipper2_rust/

### 8.3 Cuantización, limpieza y documento

La reducción de colores debe estar activa para vectorizar (paleta controlada); el dithering sigue desactivado por defecto. El mapa de etiquetas compara RGB exacto con la paleta y trata alfa 0 y alfa bajo el umbral configurable como `OUTSIDE`; nunca mezcla colores.

La limpieza de componentes pequeños se expresa en dimensiones físicas: el documento calcula áreas en mm² y advierte por debajo de 0,8 mm² (hipótesis de investigación) sin eliminar automáticamente. Los filtros configurables y la eliminación manual reversible quedan como evolución.

El documento vectorial propio (esquema v1) es la fuente de verdad: transformación píxel→mm, paleta, regiones, componentes, huecos, nodos, límites con identidad compartida, estadísticas, advertencias y validación raster de ida y vuelta (IoU por color, cobertura, píxeles distintos, componentes y huecos esperados frente a vectoriales).

---

## 9. Digitalización futura: conceptos y límites

La conversión de vector a puntadas es una etapa separada de la vectorización.

### 9.1 Tatami / relleno

Enfoque candidato:

- Scanline fill para generar líneas de relleno.
- Soporte de polígonos cóncavos y huecos.
- Rotación del ángulo de relleno.
- Separación/densidad configurable.
- Entradas/salidas de cada región.
- División de puntadas largas.
- Secuenciación de franjas y rutas.
- Tratamiento de islas y huecos.

No afirmar que el algoritmo es “perfecto” por usar scanlines. Las geometrías complejas y la ruta de recorrido requieren validación.

### 9.2 Satin

El Satin requiere una columna con dos rieles/bordes o una línea central más ancho variable. La esqueletización/eje medial puede ayudar, pero no resuelve automáticamente todas las intersecciones, esquinas agudas o formas ambiguas.

La detección automática puede sugerir Satin, pero el usuario debe poder corregir una clasificación incorrecta.

No usar una regla única como “menor a 3,5 mm = Satin”. El ancho local y la estructura longitudinal importan.

### 9.3 Underlay

Debe depender de:

- Tipo de objeto/puntada.
- Geometría y ancho.
- Material y estabilizador.
- Densidad y cobertura superior.
- Longitud y orientación de la columna.

No aplicar un underlay universal a todos los polígonos.

### 9.4 Pull compensation

Compensa deformaciones físicas del tejido e hilo. El valor debe ser configurable por objeto o perfil de material y validarse con muestras.

Un valor fijo como 0,2–0,4 mm puede servir como punto de experimentación, pero no es una constante universal ni garantiza una mejora determinada.

### 9.5 Secuenciación y solapamientos

La optimización futura puede reducir saltos y cambios de color, pero debe respetar:

- Solapamientos intencionales.
- Capas y orden de cobertura.
- Entradas/salidas.
- Saltos y cortes.
- Cambios de color.
- Estabilidad del tejido.
- Límites de movimiento de la máquina.

No prometer porcentajes de reducción de roturas de aguja sin pruebas controladas.

### 9.6 Referencia de implementación

EmbroideryCraft es un proyecto Rust de digitalización temprana que documenta generación running/triple, columnas Satin, rellenos Tatami con huecos, underlay y pull compensation. Su propio estado indica que está en alfa y que sus resultados aún no se han validado cosiendo en una máquina real.

Repositorio: https://github.com/fcroisetiere/embroiderycraft

Usarlo como material de estudio, no como garantía de calidad ni dependencia productiva.

---

## 10. PES / PEC: investigación y criterios de validación

La carpeta DATA/samples/ contiene archivos .pes reales utilizados como muestras de investigación.
- Son archivos originales de referencia.
- Nunca deben modificarse, sobrescribirse ni eliminarse.
- Deben analizarse mediante lectura binaria desde Rust.
- No asumir que los tres archivos representan todos los casos posibles del estándar PES 4.0.
- Los resultados del análisis deben documentarse, incluyendo offsets, bloques, dimensiones, puntadas, colores y particularidades.
- Deben utilizarse posteriormente como fixtures de pruebas de lectura y compatibilidad.

### 10.1 Concepto general

PES es un formato híbrido que contiene dos áreas con propósitos distintos:

- **Sección PES:** datos de diseño de alto nivel, principalmente utilizados por software de edición.
- **Sección PEC:** datos de bordado de bajo nivel, incluidos comandos de puntadas y datos auxiliares que utilizan máquinas compatibles.

La documentación de EduTechWiki explica que la sección PEC mantiene compatibilidad hacia atrás mientras versiones PES posteriores añaden información adicional alrededor de ella.

Fuente técnica de referencia:
- PES: https://edutechwiki.unige.ch/en/Embroidery_format_PES
- PEC: https://edutechwiki.unige.ch/en/Embroidery_format_PEC

Estas fuentes son documentación comunitaria/reversa, no una especificación normativa oficial completa de Brother. Contrastar con archivos reales.

### 10.2 Cabecera común

Los primeros 12 bytes de las versiones PES documentadas contienen:

| Desplazamiento | Longitud | Contenido |
|---|---:|---|
| 0–3 | 4 bytes | Firma `#PES` |
| 4–7 | 4 bytes | Versión ASCII, por ejemplo `0040` |
| 8–11 | 4 bytes | Offset absoluto de la sección PEC, `u32` little-endian |

Para una muestra con firma `#PES0040`, los bytes 0–7 corresponden a esa secuencia ASCII.

El offset debe validarse antes de usarlo: debe apuntar dentro del archivo y a una estructura PEC reconocible. No leer desde posiciones calculadas por suposición.

### 10.3 Diferencias entre versiones PES

Punto crítico:

- En PES v1, la sección de diseño utiliza bloques como `CEmbOne` y `CSewSeg`.
- No asumir que esas estructuras describen por sí solas PES 4.0.
- La sección de cabecera PES 4.0 incluye campos adicionales, como datos relacionados con bastidor y visualización del diseño.
- Los campos desconocidos deben conservarse o registrarse como desconocidos; no asignar semántica sin evidencia.

No confundir la sección PES de alto nivel con la sección PEC que contiene el flujo de puntadas de máquina.

### 10.4 PEC

La documentación técnica consultada describe una primera sección de cabecera PEC de 512 bytes. Incluye información de etiqueta `LA:`, datos de hilos/colores, dimensiones y datos de imagen/miniatura, según la disposición y versión.

La codificación de puntadas PEC contempla movimientos relativos y registros cortos/largos, además de comandos como saltos, cortes, cambios de color y fin. Los detalles de bits, banderas, tamaños y offsets deben validarse por versión y por archivos reales.

La documentación PEC describe miniaturas monocromáticas de 48 × 38 píxeles en el formato habitual. La distribución exacta de imágenes por color y otros campos debe comprobarse en muestras; no codificar offsets fijos sin validación.

### 10.5 Unidades

El futuro modelo interno usará milímetros. Algunos modelos de lectores de formatos de bordado representan movimientos de diseño en décimas de milímetro (0,1 mm). Antes de adoptar esa conversión en el escritor PES/PEC se debe validar contra archivos reales y documentación de codificación; nunca mezclar directamente píxeles, milímetros y unidades binarias.

### 10.6 `oxideav-embroidery`

La versión consultada `0.0.4` declara:

- Decodificación de PES mediante el bloque PEC integrado.
- Decodificación y codificación de PEC.
- Modelo común de movimientos relativos, puntadas, saltos, cortes y cambios de color.
- Para PES, el estado de escritura se describe como **contenedor mínimo `#PES0001`**, sin modelo de objetos vectoriales de alto nivel.
- MSRV declarado: Rust 1.95 en la release consultada.

Fuentes:
- https://docs.rs/oxideav-embroidery/0.0.4/
- https://github.com/OxideAV/oxideav-embroidery/releases

Conclusión: candidato útil para lectura PEC/PES, contraste y aprendizaje; no tomar su escritor como exportador PES 4.0 completo.

### 10.7 Corpus de referencia

Mantener muestras locales fuera del repositorio cuando tengan diseños privados:

```text
research/
  fixtures/
    pes/
      README.md
      sample-01.pes
      sample-02.pes
```

El README del corpus debe indicar para cada muestra:

- Procedencia y autorización de uso.
- Máquina o software que la generó, si se conoce.
- Firma y versión detectadas.
- Dimensiones, colores y conteo de puntadas observados.
- Rasgos relevantes del diseño.
- Resultado de los lectores independientes.
- Si fue probada físicamente y en qué máquina.

Crear un analizador binario de diagnóstico que genere JSON/Markdown. No interpretar bytes desconocidos ni modificar las muestras.

### 10.8 Validación del futuro exportador

Un PES generado no se considerará correcto únicamente por tener firma `#PES0040`.

La validación futura incluirá:

1. Estructura binaria y offsets válidos.
2. Decodificación con lector independiente.
3. Coherencia de dimensiones, colores, comandos y extents.
4. Comparación de lista de puntadas antes/después de exportar.
5. Apertura con software compatible si está disponible.
6. Prueba física en PE460L.
7. Prueba física en BP1430L.
8. Registro de resultados y muestras golden.

La compatibilidad observada por el propietario con PES 4.0 es un punto de partida para pruebas, no sustituto de esta validación.

---

## 11. Vista previa futura del bordado

No construir un motor 3D de hilos en la primera versión.

En una etapa posterior, el simulador 2D puede representar cada puntada como un trazo:

- Color tomado del hilo asignado.
- Grosor visual aproximado.
- Dirección y orientación de la puntada.
- Variación sutil de sombreado para simular hilo.
- Densidad y separación.
- Saltos no representados como hilo bordado.
- Cambios de color claramente separados.

Canvas 2D es el primer candidato para renderizar miles de segmentos y mantener fluidez. SVG seguirá siendo adecuado para la edición de regiones vectoriales. La elección final debe confirmarse con profiling y pruebas de interacción.

La visualización es una simulación orientativa; no debe presentarse como predicción exacta del resultado físico.

---

## 12. Sistema visual y agentes

El proyecto ya contiene reglas para agentes, herramientas de Impeccable y referencias CSS. Esas convenciones son la fuente de verdad visual.

Antes de modificar UI:

1. Leer todas las reglas de agentes presentes en el repositorio.
2. Inspeccionar y respetar la instalación existente de Impeccable.
3. Inicializar la configuración local `.impeccable` utilizando el procedimiento documentado por la versión instalada.
4. Leer y reutilizar `styles/base.css`.
5. Leer y reutilizar `styles/app-shell.css` (confirmar la ruta/nombre real; no crear un duplicado por una diferencia tipográfica).
6. Leer y reutilizar `styles/content-gutters.css`.
7. Revisar cualquier otro token, guía, skill o referencia visual instalada.
8. Usar Impeccable para planificar, implementar y auditar la interfaz.

No crear un segundo sistema visual, duplicar tokens, sobrescribir la guía base ni reemplazar archivos de referencia. Si un cambio a estos archivos parece necesario, justificarlo y limitarlo.

La interfaz debe ser profesional, funcional, sobria y orientada a tareas. Evitar estética genérica de dashboard, gradientes decorativos, glassmorphism, sombras exageradas, animaciones sin propósito, exceso de tarjetas y controles gigantes.

---

## 13. Documentación y estándares de ingeniería

La documentación del repositorio debe mantenerse junto al código:

- `README.md`: descripción del producto, stack, requisitos, instalación, ejecución, pruebas, arquitectura y estado actual.
- Diagramas Mermaid: arquitectura, flujo de importación/procesamiento y comunicación React–Tauri–Rust.
- Documentación de arquitectura: decisiones y límites por módulo.
- Comentarios/docstrings: explicar responsabilidad, invariantes, unidades, errores y decisiones no obvias.
- Tests: demostrar comportamiento y no solo compilar.

Cada archivo de código nuevo debe tener una responsabilidad clara y estar ubicado en el módulo correcto. Evitar archivos monolíticos y capas ceremoniales sin utilidad.

No documentar como implementada una funcionalidad que solo esté planificada.

---

## 14. Referencias principales

### Hardware Brother

- PE460L, manual oficial:  
  https://www.brother.com.ar/-/media/brother/product-catalog-media/documents/2021/12/03/15/06/pe460l_manual-instrucciones.pdf
- BP1430L, ficha oficial:  
  https://www.brother.cl/-/media/brother/product-catalog-media/documents/2020/12/03/10/22/cl_bp1430l.pdf

### Formato PES / PEC

- EduTechWiki PES: https://edutechwiki.unige.ch/en/Embroidery_format_PES
- EduTechWiki PEC: https://edutechwiki.unige.ch/en/Embroidery_format_PEC
- FileFormat PES overview: https://docs.fileformat.com/misc/pes/
- PyEmbroidery: https://github.com/EmbroidePy/pyembroidery
- oxideav-embroidery: https://github.com/OxideAV/oxideav-embroidery

### Rust e imagen

- image: https://docs.rs/image/latest/image/
- libimgquant: https://docs.rs/libimgquant/latest/libimgquant/
- palette: https://docs.rs/palette/latest/palette/
- fast_image_resize: https://docs.rs/fast_image_resize/latest/fast_image_resize/
- VTracer: https://docs.rs/vtracer/latest/vtracer/
- Clipper2 Rust: https://docs.rs/clipper2-rust/latest/clipper2_rust/
- EmbroideryCraft: https://github.com/fcroisetiere/embroiderycraft

### Tauri

- Dialog plugin: https://v2.tauri.app/plugin/dialog/
- Tauri Commands: https://v2.tauri.app/develop/calling-rust/

---

## 15. Registro de decisiones y pendientes

### Decisiones actuales

- Aplicación local de escritorio con Tauri 2.
- React + TypeScript + Vite en frontend y Rust para procesamiento.
- React Router para rutas internas.
- Zustand para estado de flujo y preferencias.
- Sonner para notificaciones toast.
- Lucide React para iconos.
- Tauri Dialog para abrir imágenes.
- SVG para edición vectorial futura y Canvas 2D para simulación futura.
- No hay selección de máquina en el paso de bastidor.
- Favoritos se muestran primero y persisten localmente.
- Imagen original inmutable y pipeline no destructivo.
- Orden del flujo en Fase 1.4: Imagen → Procesamiento → Bastidor → Vectorización.
- Máscara editable en Rust con estados sin corrección / borrar / restaurar e historial por deltas de píxeles; las ediciones sobreviven a cambios de ajustes y no se persisten todavía entre sesiones.
- Selección de región por semilla y tolerancia sobre la imagen base visible, con conectividad 4 y sin atravesar píxeles transparentes.
- Visor con zoom/pan solo visual (100–800 % del encuadre ajustado) y coordenadas normalizadas para muestreo, selección y pincel.
- Preview cuantizada fiel a la paleta mediante reescalado por vecino más cercano; sin interpolación CSS en ese modo.
- Herramienta Lazo temporal en frontend para seleccionar un polígono libre; la eliminación múltiple de colores y la unión dirigida se ejecutan por acción explícita y se guardan como operaciones semánticas compactas (polígono + RGBA exactos) en el historial compartido, como un único paso atómico por acción, nunca como copia RGBA.
- El resultado cuantizado base se mantiene separado y cacheado por ajustes/versión de máscara; las operaciones locales de color se reaplican en orden cronológico cuando se regenera la base, exigiendo colores exactos en la paleta base para las uniones. La paleta final se recalcula con recuentos reales por color.
- El indicador de procesamiento se deriva del estado real de la solicitud vigente (`isProcessing` y control de peticiones obsoletas), sin estados duplicados; la animación se desactiva con `prefers-reduced-motion`.
- Vectorización (Fase 1.4) con VTracer 1.0 como biblioteca (Cutout + Spline, frontend categórico exacto) y documento vectorial propio en milímetros; validación con Clipper2 y comparación raster de ida y vuelta.
- Los límites geométricos tienen identidad única y se comparten entre regiones adyacentes en sentidos opuestos; editar un nodo o una manija actualiza todas las regiones que lo usan.
- El documento vectorial y su historial viven en memoria de la sesión; si cambia el raster o el diseño, el documento se marca obsoleto y se bloquea su edición hasta volver a vectorizar.
- Los componentes pequeños se advierten (0,8 mm² como hipótesis) y nunca se eliminan automáticamente.
- Digitalización de puntadas, simulación y PES son fases posteriores.

### Pendientes que no deben resolverse inventando datos

- Verificar con documentación y pruebas si la PE460L expone exactamente las tres áreas pequeñas como presets independientes.
- Confirmar compatibilidad de cualquier bastidor/accesorio pequeño con BP1430L antes de etiquetarlo como compatible.
- Confirmar perfiles de color y orientación EXIF de formatos de imagen en la implementación.
- Probar métodos de limpieza de ruido que preserven bordes de logos y texto.
- Validar físicamente (no solo geométricamente) el umbral de 0,8 mm² para componentes pequeños antes de convertir la advertencia en eliminación automática o en regla de digitalización.
- Ajustar `corner_threshold`, `length_threshold`, `splice_threshold` y `simplify` con logotipos reales del usuario y registrar los valores elegidos.
- Definir la política de cancelación de una vectorización en curso y la persistencia del documento vectorial con el proyecto.
- Conseguir y documentar muestras PES/PEC autorizadas de ambas máquinas.
- Validar en detalle la estructura PES 4.0 y los campos adicionales del encabezado.
- Diseñar el modelo intermedio de objetos/puntadas antes de implementar Satin/Tatami.
- Probar archivos exportados físicamente antes de declarar compatibilidad productiva.

---

**Regla final:** cuando una decisión técnica no esté respaldada por el documento, una prueba o una fuente verificable, marcarla como pendiente. La prioridad es producir un resultado confiable y profesional, no aparentar que el motor ya resuelve problemas que todavía no se han validado.
