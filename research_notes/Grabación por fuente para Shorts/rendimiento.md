# Rendimiento, formatos y sincronización

## Sesiones de hardware y presupuesto del Mac

### Conclusión

Cada flujo con píxeles distintos necesita codificarse. El MVP debería probar un programa y dos fuentes aisladas a 30 fps en el Mac objetivo, con VideoToolbox por hardware y métricas que permitan proteger la emisión.

### Hallazgos citados

- VideoToolbox crea una sesión para una secuencia de fotogramas con tamaño y códec configurados y recibe el PTS y la duración al enviar cada frame. Apple advierte que los buffers externos al pool de VideoToolbox pueden incrementar la probabilidad de una copia. [Sesión de compresión de Apple](https://developer.apple.com/documentation/videotoolbox/vtcompressionsession-api-collection?changes=_6) · [Creación y buffers](https://developer.apple.com/documentation/videotoolbox/vtcompressionsessioncreate%28allocator%3Awidth%3Aheight%3Acodectype%3Aencoderspecification%3Aimagebufferattributes%3Acompresseddataallocator%3Aoutputcallback%3Arefcon%3Acompressionsessionout%3A%29?changes=_7_6&language=objc)
- Solicitar explícitamente el codificador por hardware puede impedir crear la sesión si el formato no está admitido o los recursos están ocupados. VideoToolbox expone una propiedad para comprobar la aceleración efectiva. [Requisito de aceleración](https://developer.apple.com/documentation/videotoolbox/kvtvideoencoderspecification_requirehardwareacceleratedvideoencoder?changes=_3_1_8_7_5&language=objc) · [Aceleración efectiva](https://developer.apple.com/documentation/videotoolbox/kvtcompressionpropertykey_usinghardwareacceleratedvideoencoder)
- El host del repositorio identificó un Apple M4 Pro mediante `sysctl -n machdep.cpu.brand_string`. Apple enumera un motor de codificación de vídeo para M4 Pro y dos para M4 Max. Es un dato físico y no da un número máximo garantizado de sesiones a una combinación concreta de resoluciones y fps. [Especificaciones MacBook Pro M4 Pro y M4 Max](https://support.apple.com/en-us/121553)
- Flive configura H.264 y HEVC por hardware con aceleración requerida, registra qué se usó y declara entrada NV12 de rango de vídeo a VideoToolbox. Usa un codificador propio en grabación de alta calidad. Con «Igual que la emisión» puede reutilizar el del lienzo principal. Un programa grabado en alta calidad a la vez que un directo horizontal puede ocupar dos sesiones incluso antes de añadir las dos fuentes aisladas. [Selección del codificador](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/video_encoder.rs#L233) · [Configuración de la grabación](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/core.rs#L1069)
- Flive dispone de contadores de frames codificados/fallidos y de descartes por grabador, y puede registrar tiempos de composición, preview, envío a VideoToolbox y frames saltados con `MIDULIVE_FRAME_TIMINGS=1`. [Contadores de VideoToolbox](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/video_encoder.rs#L567) · [Cola de grabación](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/recorder.rs#L128) · [Activación de métricas](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/mod.rs#L29) · [Registro por frame](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/core.rs#L2411)
- Flive calcula 18 Mbps como objetivo de respaldo y metadatos para el modo de alta calidad a 1080p30. El codificador intenta `Quality=0.84` en ese modo, así que 18 Mbps no es un límite de tamaño del archivo. El grabador comprueba el espacio libre y aplica un umbral actual de 2 GiB. [Calidad y bitrates de respaldo](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/config.rs#L329) · [Espacio libre](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/recorder.rs#L185)

### Inferencias y propuestas

- Prueba inicial, a confirmar en este M4 Pro: programa 1080p30, pantalla 1080p30, cámara hasta 1080p30 y después 1440p30 para pantalla si hace falta legibilidad de código. Tres 1080p30 son ≈187 millones de píxeles enviados a codificar por segundo. Una cuarta salida compuesta 1080×1920 a 30 fps suma ≈62 millones. Si el directo principal 1080p60 sigue en un encoder propio, contabilizarlo también. Estas cifras describen el flujo de entrada y no predicen utilización ni límite de VideoToolbox.
- Con tasas **medias ilustrativas** de 18 Mbps de programa, 16 Mbps de pantalla, 8 Mbps de cámara y AAC a 0,16 Mbps en el programa, la suma de 42,16 Mbps equivale a ≈19,0 GB decimales por hora y ≈38 GB en dos horas antes de margen e índices. Fórmula: `GB/h = Mbps × 0,45`. Los dos ISO agregan ≈10,8 GB/h frente al programa de este ejemplo. Si se duplica el AAC de referencia en ambos ISO se añaden ≈0,14 GB/h en total.
- Una futura voz mono y sistema estéreo en WAV PCM a 48 kHz y 24 bits agregarían ≈1,56 GB/h. Se calcula a partir de muestras/s × bits/muestra × canales × tiempo. Esta exportación de pistas de audio es independiente de guardar vídeo aislado.
- Medir baseline programa+directo y añadir cámara/pantalla de una en una. Hacer prueba de 30–60 min con escena real, código en Retina, desplazamiento rápido, cambios de escena, audio, overlay y grabación concurrente. Registrar chip/macOS/códecs, hardware efectivo por salida, fps, p95/p99 del tiempo de render, frames saltados, frames descartados por archivo, picos de la cola, GB/h y sincronía al inicio y al final. Probar combinación horizontal+vertical y un destino de disco externo si se ofrece ese caso.
- Si un ISO no puede iniciar en hardware, avisar qué fuente falló y permitir mantener Programa. Preferir reducir la resolución/fps de los ISO para conseguir estabilidad antes de elevar carga de CPU con software. Mantener colas acotadas y fallos aislados, con visibilidad de descartes y cierre independiente. Son decisiones propuestas, no resultados de rendimiento.

### Pendientes

- No se encontró una garantía pública de Apple sobre cuántos encoders VideoToolbox simultáneos específicos admite M4 Pro. No se corrió un benchmark con cámaras ni pantalla durante la investigación, por lo que las estimaciones deben validarse con una sesión real.

## Contenedores, códecs y compatibilidad de edición

### Conclusión

Propuesta inicial: carpeta de toma con un MP4 ordinario por fuente, H.264 como perfil interoperable, HEVC como opción para quien valide su editor, audio mezclado de referencia y un manifiesto de sincronía. Un solo contenedor con pistas de vídeo es técnicamente viable y requiere validar por editor cómo expone esas pistas.

### Hallazgos citados

- QuickTime e ISO BMFF organizan el contenido en pistas. AVFoundation contempla varios inputs concurrentes y consultar si el contenedor soporta un input. La documentación de formato no garantiza que los editores presenten todas las pistas de vídeo como ángulos independientes en su interfaz. [ISO BMFF y estructura de pistas](https://developer.apple.com/av-foundation/Stereo-Video-ISOBMFF-Extensions.pdf#page=3) · [Inputs concurrentes](https://developer.apple.com/documentation/avfoundation/avassetwriterinput?changes=_5_8) · [Comprobación de inputs](https://developer.apple.com/documentation/avfoundation/avassetwriter/availablemediatypes)
- Adobe documenta importación de H.264 y HEVC y de archivos MP4/MOV, además de un flujo multicámara con varios clips y sincronización mediante timecode, audio, puntos o marcadores. Final Cut Pro documenta H.264, HEVC y ProRes, y sincronización de ángulos mediante timecode o audio. [Formatos de Adobe Premiere](https://helpx.adobe.com/premiere/desktop/organize-media/import-files/supported-file-formats.html) · [Multicámara de Adobe Premiere](https://helpx.adobe.com/premiere/desktop/edit-projects/set-up-multi-camera-sequences-for-editing/create-a-multi-camera-source-sequence.html) · [Formatos de Final Cut Pro](https://support.apple.com/nl-nl/guide/final-cut-pro/ver2833f855/12.4/mac/26.6) · [Multicámara de Final Cut Pro](https://support.apple.com/en-ca/guide/final-cut-pro/ver23c764f1/mac)
- ProRes es intraframe y Apple publica ≈102 Mbps para un único ProRes 422 LT 1080p29,97. Eso serían ≈45,9 GB/h para un solo ángulo, frente a ≈7,2 GB/h de una pantalla a 16 Mbps en el ejemplo H.264/HEVC. [Apple ProRes White Paper](https://www.apple.com/final-cut-pro/docs/Apple_ProRes.pdf#page=7)

### Inferencias y propuestas

- Archivos independientes son un MVP de importación directo y reutilizan el escritor actual por salida. Multiplexar varios vídeos juntos no reduce los encoders y haría que el muxer, la recuperación y la exposición de ángulos requirieran cambios y pruebas adicionales. Puede ser opción de empaquetado posterior.
- Mantener la relación de aspecto natural de cámara y pantalla, SDR Rec.709 como perfil inicial y resolución fija durante el archivo. Evitar convertir permanentemente la fuente en un recorte vertical de emisión. «Sin recorte de escena» no significa «a resolución nativa del dispositivo» si la captura ya fue escalada. ScreenCaptureKit permite definir tamaño de salida y proporciona rectángulo de contenido y escalas, importantes en ventanas redimensionadas y pantallas de alta densidad. [Configuración de ScreenCaptureKit](https://developer.apple.com/documentation/ScreenCaptureKit/SCStreamConfiguration?changes=_6) · [Metadatos y escalado de ventanas](https://developer.apple.com/videos/play/wwdc2022/10155/)
- El audio mezclado del Programa sirve para el Short inicial. Si se quiere sincronización automática por forma de onda en un editor externo, duplicar como pista de referencia ese AAC en los dos ISO o generar intercambio con timecode. Un JSON propietario conserva la sincronización dentro de Flive, y no se debe afirmar que Premiere o Final Cut lo importen como multicámara de forma nativa.

### Pendientes

- Validar importación de archivos reales en el editor que utiliza el usuario. No se hicieron pruebas de importación multicámara, ni se comprobó un contenedor concreto con múltiples pistas de vídeo.

## Línea de tiempo común y recortes precisos

### Conclusión

Conservar el reloj monotónico de toda la toma y el origen efectivo de cada MP4. El marcador se traduce a la línea de tiempo de cada archivo y el Short se decodifica, compone en vertical y vuelve a codificar durante la exportación.

### Hallazgos citados

- Core Media ofrece reloj del host, relojes de audio y conversión entre relojes. Apple explica que AVAssetWriter puede injertar un tramo vacío para fuentes que comienzan tarde en QuickTime. Flive tiene un escritor MP4 propio, por lo que esa semántica no se aplica automáticamente. [CMClock y deriva](https://developer.apple.com/documentation/coremedia/cmclock) · [Conversión de tiempos](https://developer.apple.com/documentation/coremedia/cmclock-api) · [Inicio de sesión con AVAssetWriter](https://developer.apple.com/documentation/avfoundation/avassetwriter/startsession%28atsourcetime%3A%29?changes=_9)
- En Flive, las tareas de vídeo calculan el PTS a partir de `tick - Session.started`. Cada grabador espera su primer fotograma clave y lo rebasa a cero, y el marcador se actualiza desde el PTS realmente indexado del MP4. Por eso «00:00» no necesariamente denota el mismo instante para dos grabadores aunque se inicien con el mismo botón. [PTS del motor](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/core.rs#L2301) · [Rebase a primer keyframe](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/recorder.rs#L218) · [Reloj del marcador](https://github.com/el-frontend/frontlive/blob/9ead915ea2f7502a2ed6148aa6713890476b446f/src/engine/recorder.rs#L86)
- FFmpeg documenta que seek de entrada localiza un punto anterior y que, al transcodificar con búsqueda precisa, descarta la parte adicional. La copia de paquetes conserva ese tramo cuando se usa ese seek. Los filtros de trim trabajan con timestamps y, por sí solos, no los reinician. FFprobe puede reportar PTS, duración y stream de cada paquete. [Búsqueda y clon de paquetes de FFmpeg](https://ffmpeg.org/ffmpeg.html) · [Filtros de FFmpeg](https://ffmpeg.org/ffmpeg-filters.html) · [PTS en ffprobe](https://ffmpeg.org/ffprobe-all.html)

### Inferencias y propuestas

- Guardar por toma un identificador, origen de Programa y, para cada archivo o segmento, el primer PTS real en reloj común, intervalo cubierto, fps, dimensiones y estado. Mantener `.markers.json` y calcular `tiempo_toma = origen_programa + posición_marcador` y `posición_fuente = tiempo_toma - origen_fuente`. Si la fuente empezó tarde o se desconectó, indicar el hueco o usar Programa como sustituto. Marcar la cobertura en el manifiesto es más robusto que equiparar tiempos cero.
- Para comprobación, generar destello/pulso visual común y palmada de referencia al inicio y al final de toma larga. Verificar que el mismo marcador apunta al fotograma buscado en las salidas y que la deriva observada está dentro del objetivo acordado (por ejemplo ±1 fotograma, aproximadamente 33 ms a 30 fps, como criterio de aceptación propuesto). Contrastar pts con `ffprobe -show_packets -show_entries packet=pts_time,duration_time,flags`.
- Recortar desde un rango editable alrededor del marcador. Aplicar desfase de cada fuente antes de rebasar la salida a cero. Hacer composición vertical, escala, recorte y audio mezclado en posproducción e iniciar un encode nuevo. Reservar copia directa para exportación de material ya compuesto cuando basta un límite alineado al fotograma clave, con verificación en el reproductor/editor.

### Pendientes

- Determinar cómo mantener cobertura cuando una fuente seleccionada desaparece o cambia de dispositivo. Probar el origen real de medios con un breve retraso intencional y tras recuperaciones antes de asegurar precisión de recortes.
