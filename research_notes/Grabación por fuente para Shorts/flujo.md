# Grabación por fuente y flujo de Shorts

## Qué resuelven OBS, Aitum y Riverside

### Takeaway

Source Record y Riverside sirven de referencia para entregar material editable por fuente. Aitum muestra el otro flujo, guardar una composición vertical terminada que se puede recortar enseguida.

### Cited Findings

- **OBS + Source Record** añade un filtro para grabar individualmente la fuente a la que se aplica. La ficha la publica Exeldro y anuncia opciones recientes para guardar el búfer de repetición por atajo. El filtro es una extensión de OBS. [Ficha de Exeldro en OBS](https://obsproject.com/forum/resources/source-record.1285/) · [Repositorio del filtro](https://github.com/exeldro/obs-source-record)
- **Aitum Vertical** mantiene un lienzo adicional con escenas enlazables a las horizontales. Su implementación crea una salida de grabación de ese lienzo y una salida de búfer de repetición para Backtrack. Ambos reciben la escena vertical ya compuesta. [Ficha de Aitum en OBS](https://obsproject.com/forum/resources/aitum-vertical.1715/) · [Implementación de Aitum](https://github.com/Aitum/obs-vertical-canvas/blob/main/vertical-canvas.cpp)
- **OBS Replay Buffer** permite activar la retención de repetición y asignar un atajo para guardar esa ventana. [Guía de OBS](https://obsproject.com/kb/OBS-Studio-Overview)
- **Riverside** entrega MP4 de participantes y WAV de audio independientes y documenta que la pantalla compartida también se puede descargar por separado. Distingue originales sin relleno de archivos alineados con cuadros negros o silencio inicial para que entren en el momento correcto al colocarlos juntos. Su app de Mac y su app móvil generan pistas originales sin relleno según esa guía. [Pistas de alta calidad](https://support.riverside.com/hc/en-us/articles/5260109014045-About-high-quality-tracks) · [Descarga de pantallas compartidas](https://support.riverside.com/hc/en-us/articles/5456395023005-Download-Media-Board-or-screen-share-tracks) · [Pistas alineadas y originales](https://support.riverside.com/hc/en-us/articles/6518046195613-What-is-the-difference-between-an-aligned-track-and-a-raw-track)
- El paquete de línea de tiempo de Riverside puede incluir archivos de intercambio XML o AAF, videos MP4 alineados, WAV separados y marcas. Su editor demuestra que las pistas y un formato vertical se pueden editar y volver a exportar tras grabar. [Contenido del paquete](https://support.riverside.com/hc/en-us/articles/19268289237661-Export-edited-timeline-What-s-included) · [Demostración del editor](https://riverside.com/university-videos/editor-clips-walkthrough)

### Inferences

- Una grabación del **Programa** conserva la emisión como referencia y respaldo. Una grabación vertical compuesta acelera publicar cuando la disposición ya sirve. Los archivos de **cámara y ventana/demo** ofrecen capacidad para variar la disposición por fragmento, hacer cámara a pantalla completa o rescatar una sección que quedó tapada por rótulos durante el directo. El criterio es qué margen de edición quiere conservar ElFrontend.
- Un recorte centrado de una composición 1920×1080 a 9:16, manteniendo la altura original, toma unos 608 de sus 1920 píxeles de ancho, aproximadamente el 32 %. Esta geometría explica por qué un directo con código y cámara lateral pierde contexto si únicamente se recorta el programa. Con originales se puede reencuadrar la zona clave de la ventana, mostrar cámara arriba o alternar ambos.

### Gaps

- Las fuentes oficiales corroboran funciones y formatos, sin establecer un rendimiento comparable entre productos para el Mac del usuario. Las recomendaciones de tamaño, tasa y aceptación deben rotularse como objetivos de Flive cuando aparezcan en el informe.

## Qué entregar a quien edita y cómo usar los marcadores

### Takeaway

Una carpeta por sesión con MP4 separados, audio maestro y una línea de tiempo común permite montar un Short manualmente desde el primer día. La acción **Crear clip desde marcador** puede reutilizar los mismos archivos después.

### Cited Findings

- Flive ya guarda marcas con nota en un archivo `.markers.json` junto al MP4, tomando el tiempo del último fotograma de la grabación. El sidecar usa milisegundos en `position_ms`. [Guía de marcadores](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/docs/GUIDE.md#L35) · [Modelo de marcador](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/recorder/markers.rs#L12)
- Premiere permite alinear clips por código de tiempo, audio presente en todos los clips y marcadores, además de conservar huecos en una secuencia multicámara configurada para ese fin. Final Cut Pro documenta la sincronización por código de tiempo y la importación XML de clips y proyectos. [Adobe, secuencia multicámara](https://helpx.adobe.com/premiere/desktop/edit-projects/set-up-multi-camera-sequences-for-editing/create-a-multi-camera-source-sequence.html) · [Apple, sincronizar clips](https://support.apple.com/guide/final-cut-pro/verc1fabc30/mac) · [Apple, intercambio XML](https://support.apple.com/guide/final-cut-pro/verdbd66ae/mac)
- FFmpeg documenta que una búsqueda con copia de paquetes puede conservar un tramo desde el punto de búsqueda anterior al pedido. Si se transcodifica con búsqueda precisa, puede descodificar y descartar ese tramo antes de exportar. En consecuencia, copiar sin recodificar no garantiza que un corte empiece en el fotograma marcado si ese punto no es decodificable de forma independiente. [FFmpeg, búsqueda `-ss`](https://ffmpeg.org/ffmpeg.html#Main-options)

### Inferences

- **Primera versión de Flive:** selector explícito de Cámara y Ventana o Pantalla, la grabación habitual del programa, un MP4 H.264 sin rótulos ni transformaciones de escena por cada fuente seleccionada y audio maestro sincronizado. Se puede usar el audio del programa inicialmente como pista maestra y sumar más tarde WAV separados de voz y sistema. Evitar abrir por omisión una captura oculta o una segunda ventana inesperada. Mostrar que una fuente marcada sigue registrándose aunque cambie la escena, con indicador por fuente y acción para detener o excluir una fuente sensible.
- **Carpeta y contrato de edición:** `programa.mp4`, `camara.mp4`, `ventana.mp4`, `programa.markers.json` y `sesion.json`. Audio maestro en programa o en `mezcla.wav` si se implementa exportar una pista de referencia. Usar nombres de archivo relativos y estables, ID de sesión, versión, identificadores de fuente, tipo de pista, dimensiones, FPS, origen de tiempo, desplazamiento de cada archivo respecto del programa, duración, intervalos de presencia/huecos y estado de cierre por archivo. El JSON sirve a Flive y a scripts; un exportador de línea de tiempo añade después interoperabilidad directa con editores.
- **Alineación para importación manual:** entregar archivos referidos a un mismo cero. Si se permite entrada tardía en el MVP, rellenar con negro/silencio o representar el desplazamiento y los huecos de manera explícita en un exportador. Un archivo de cámara sin audio de referencia no se alinea por forma de onda, así que al menos entregar duración/relleno aprovechable o offsets legibles. En la prueba de banco verificar concordancia al inicio y tras un tramo largo con dos eventos visibles/audibles, cambio de escena y pérdida de fuente. Proponer sincronía dentro de un fotograma como criterio, no garantía actual.
- **Uso real:** en un directo técnico se marca «aparece el error de Vite» con el atajo ya existente. Tras grabar, importar cámara, ventana y audio maestro alineados, localizar el marcador y montar la secuencia vertical. Usar cámara grande para la primera frase, reencuadrar terminal/IDE para que se lea durante la demo y terminar con recapitulación. Permitir editar inicio y fin alrededor de una marca, por ejemplo 15 s antes y 30 s después como ventana inicial propuesta, ajustada al rango disponible. Plantillas propuestas cámara + pantalla apiladas, solo pantalla con cámara pequeña y solo cámara. Un rótulo, subtítulos y reencuadre implican una nueva composición del Short.
- **Orden de evolución:** captura continua por fuente y montaje manual primero. Después `Crear clip` desde un marcador, con selección de fuentes, plantilla y rangos editables. Finalmente, si se quiere reducir disco o publicar mientras se emite, un búfer común por tiempo de sesión y fotogramas clave, que preserve pre-roll y post-roll de la misma ventana en todos los archivos. Un clip de Backtrack de un solo lienzo es más rápido y sirve cuando esa composición ya estaba bien preparada.

### Gaps

- Antes de incorporar intercambios XML/AAF, queda verificar las versiones concretas del editor que usa el usuario y si hace falta preservar rótulos como elementos editables. El MP4 editado y el material por fuente ya permiten el caso base.

## Qué publicar en YouTube

### Takeaway

Un preset 1080×1920 en MP4 H.264 con AAC es una elección práctica para el resultado final. Los originales pueden conservar su relación de aspecto y el encuadre de la captura.

### Cited Findings

- YouTube Studio admite Shorts de relación cuadrada o vertical de hasta tres minutos. Para un Short de más de un minuto, YouTube bloquea la reproducción si tiene una reclamación de copyright activa. [Subir Shorts](https://support.google.com/youtube/answer/12779649) · [Shorts de hasta tres minutos](https://support.google.com/youtube/answer/15424877)
- La ayuda oficial ofrece MP4/H.264 y AAC como parámetros de exportación recomendados. 1080×1920 es el preset vertical propuesto para Flive, no una dimensión exigida por esta guía de Shorts. [Ajustes de codificación recomendados](https://support.google.com/youtube/answer/1722171) · [Solución de problemas de formatos](https://support.google.com/youtube/answer/58134)
- Premiere ofrece reencuadre por clip o secuencia para relaciones cuadrada y vertical, y permite fijar la resolución de salida en las versiones cubiertas por su documentación actual. [Adobe Auto Reframe](https://helpx.adobe.com/premiere/desktop/add-video-effects/commonly-used-effects/auto-reframe-overview.html)

### Inferences

- Guardar cámara y demo a su aspecto original y aplicar 9:16 en el paso de montaje mantiene opciones para Shorts y otros usos. Exportar 1080×1920 y conservar los originales junto con el proyecto.
- En demos con audio del sistema o música de fondo, separar voz y sistema facilita retirar un fragmento de audio en edición si hace falta. La separación de audio es una ampliación de alcance frente al caso base de dos salidas de video.

### Gaps

- YouTube no impone 30 FPS en la guía citada. Mantener un ritmo coherente con la sesión y comprobar legibilidad en móvil forman parte de la propuesta de preset y pruebas de aceptación.
