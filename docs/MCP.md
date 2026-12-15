# Controlar Flive desde un cliente MCP

Flive incluye un servidor [MCP con transporte Streamable HTTP](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). El servidor está apagado al abrir la app y solo escucha en el propio Mac. Funciona con clientes que permiten configurar un token Bearer y enviar peticiones HTTP sin cabecera `Origin`.

Puedes ensayar cómo se aprueba o revoca el acceso desde el navegador en la [demo de control remoto de Flive](https://flive.elfrontend.com/#control).

## Invitar a alguien

1. En el Mac de producción, abre **Ajustes → MCP** y activa el servidor. El botón **MCP** en la barra superior indica que está activo y muestra el número de solicitudes pendientes.
2. Pulsa **Crear y copiar clave**. Envía la clave por un canal privado a la persona que controlará el directo. Usa una distinta por cliente. Flive solo muestra los seis últimos caracteres y no guarda las claves en el perfil. La clave completa queda en el portapapeles hasta que lo sustituyas.
3. En el cliente MCP, configura la URL `http://127.0.0.1:47831/mcp` y el transporte **Streamable HTTP**. Si hay un campo de token Bearer, pega solo la clave. Si pide cabeceras, usa `Authorization: Bearer <clave>`. Para otro equipo, abre primero el túnel descrito abajo.
4. Conecta el cliente. En Flive, confirma con la persona los seis últimos caracteres de la clave. El nombre que aparece lo declara el propio cliente. Pulsa **Aprobar** o **Rechazar**. La conexión inicial espera hasta 30 segundos. Si el cliente agota el tiempo, aprueba la solicitud y vuelve a conectar con la misma clave.
5. Prueba con «Consulta las escenas de Flive y dime cuál está en programa». Esta consulta no modifica la emisión.

Las invitaciones sin aprobar caducan a los 10 minutos. Cada clave aprobada permite reconexiones y da acceso a **todas** las herramientas hasta pulsar **Revocar**, apagar el servidor o cerrar Flive. Cualquier persona que tenga una copia de la clave aprobada puede usarla. Puedes mantener hasta 12 claves entre aprobadas y pendientes.

## Desde otro equipo

Si la persona ya tiene acceso SSH autorizado al Mac, puede ejecutar este comando en su equipo, sustituyendo `usuario@mac-de-produccion` por el destino SSH real.

```sh
ssh -N -o ExitOnForwardFailure=yes -L 127.0.0.1:47831:127.0.0.1:47831 usuario@mac-de-produccion
```

También puedes abrir el túnel desde el Mac de producción si tienes acceso SSH al equipo de la persona y ese servidor permite reenvío remoto limitado a localhost.

```sh
ssh -N -o ExitOnForwardFailure=yes -R 127.0.0.1:47831:127.0.0.1:47831 usuario@equipo-del-operador
```

Elige una de las dos opciones. Mantén el túnel abierto durante la sesión y usa la misma URL local en el cliente. No publiques el puerto HTTP en Internet. Al terminar, revoca la clave en Flive y cierra el túnel con `Ctrl+C`. Cerrar el túnel por sí solo conserva la autorización.

## Herramientas

Usa `get_status` para consultar los identificadores reales. Los números de la tabla son ejemplos.

| Herramienta | Ejemplo de argumentos | Efecto |
| --- | --- | --- |
| `get_status` | `{}` | Consulta escenas, programa, vista previa, rótulos de la escena activa, audio, grabación y emisión. `recording_vertical` indica si se está grabando el segundo MP4. |
| `set_recording` | `{"recording":true}` | Inicia la grabación local con los ajustes de Flive. Si activaste **Segundo MP4 vertical**, graba ambos lienzos. Usa `false` para detener la grabación. |
| `select_scene` | `{"scene_id":7}` | Selecciona una escena. |
| `apply_preview` | `{"scene_id":7}` | Pasa al programa todos los cambios pendientes si esa escena sigue en la vista previa. |
| `create_banner` | `{"scene_id":7,"format":"ticker","text":"Volvemos en cinco minutos","visible":true}` | Guarda un cintillo y devuelve su identificador. También admite `banner` y `lower_third`, este último con `subtitle` opcional. |
| `set_banner` | `{"scene_id":7,"banner_id":12,"visible":false}` | Oculta o muestra el rótulo en ambos lienzos. Puede actualizar su texto y subtítulo. |
| `set_audio` | `{"channel":"mic","volume":0.8,"muted":false}` | Cambia volumen, silencio o ambos. Admite `mic` y `system` habilitados localmente. El volumen va de 0 a 1.5 y 1 equivale al 100 %. |
| `send_chat` | `{"platform":"twitch","text":"¡Bienvenidos!"}` | Encola un mensaje con la cuenta conectada de Twitch o YouTube (`youtube`). La plataforma confirma la entrega por separado. |

En **modo estudio**, los cambios de escena y rótulos quedan en la vista previa hasta aplicar los cambios. Fuera de ese modo se ven inmediatamente. La grabación y el audio siempre afectan al programa. Las herramientas no inician ni detienen la emisión, no habilitan dispositivos y no ejecutan comandos de moderación.

Los rótulos y subtítulos admiten 100 caracteres, los cintillos 200. A partir de 64 rótulos en una escena, reutiliza uno con `set_banner`. El chat admite una línea de hasta 500 caracteres en Twitch o 200 en YouTube. Los mensajes que empiezan con `/` o `.` se rechazan.
