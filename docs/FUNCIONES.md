# Funciones en detalle

## Aspecto

Diseñado como el **Finder de macOS**:
- Ventana sin marco con los tres botones de colores; se arrastra por la barra y se maximiza con
  doble clic.
- Barra lateral con **Favoritos**, **Ubicaciones** (unidades con una barra de ocupación, roja si
  quedan menos del 10 %), **Red**, **Búsquedas** y **Etiquetas**.
- Barra de herramientas unificada: atrás/adelante, título, vista iconos/lista/columnas/galería, etiquetas, menú
  «•••» y búsqueda.
- Pestañas al estilo Finder (solo aparecen con más de una), barra de ruta y barra de estado abajo.
- Modo claro, oscuro o el de Windows («•••» › Apariencia).

## Qué hace

- **Vistas**: **iconos** con miniaturas de fotos, vídeos y PDF (Ctrl+1), **lista** con columnas
  que se ensanchan arrastrando (Ctrl+2), **columnas** como el Finder (Ctrl+3, ← y → para moverse)
  y **galería** (Ctrl+4): la vista previa grande arriba (imagen, vídeo, PDF o texto) y una tira de
  miniaturas debajo que se recorre con ← → o la rueda. Están virtualizadas: 100.000 elementos sin
  problema.
- **Comprimidos como carpetas**: ZIP, 7z, RAR, tar (.tar.gz, .tar.xz, .tar.bz2) e ISO se abren con
  doble clic y se navega dentro como en una carpeta:
  - **Se pueden cambiar** los ZIP, 7z y tar: pegar o soltar archivos dentro, nueva carpeta, cambiar
    el nombre (F2) y quitar (Supr, con confirmación). Se reescribe a un temporal junto al original
    y se cambia por él al terminar (si algo falla, el original queda intacto); en ZIP lo que no
    cambia se copia sin volver a comprimir. RAR e ISO siguen siendo de solo lectura.
  - Vista previa, miniaturas (ZIP, RAR, ISO y tar) y búsqueda dentro del comprimido.
  - Abrir un archivo de dentro lo extrae a un temporal y lo abre; Copiar (Ctrl+C) y arrastrar
    fuera lo extraen primero.
  - «Extraer aquí» (todo) y «Extraer junto al comprimido» (lo seleccionado), con deshacer.
  - «Comprimir en ZIP» la selección, o **«Comprimir…»** para elegir nombre, **ZIP o 7z** (LZMA2)
    y una **contraseña** opcional (AES-256; en 7z también cifra los nombres).
  - **Comprimidos con contraseña** (ZIP, 7z y RAR): se pide al abrirlos, copiar o extraer, y se
    repite lo que se estaba haciendo. Solo se recuerda en memoria mientras el explorador está
    abierto.
  - Los nombres con `..` o rutas absolutas se ignoran.
  - El contenido se lee una vez y se guarda en caché mientras el archivo no cambie (1–20 ms).
- **Mapa de uso del disco** (Ctrl+Mayús+U, menú «•••» o clic derecho en una carpeta o unidad):
  rectángulos proporcionales al tamaño, carpetas anidadas y colores por tipo, con la leyenda de
  cuánto ocupa cada tipo. Clic para entrar en una carpeta, Esc para salir; doble clic en un archivo
  lo muestra en la lista. En una unidad entera se ve también el espacio del sistema que no se puede
  leer. Una carpeta de 95,7 GB y 246.638 archivos se analiza en 3,7 s.
- **Duplicados** (menú «•••» o clic derecho en una carpeta → «Buscar duplicados aquí»): archivos
  con el **mismo nombre, el mismo tamaño y el mismo contenido** en la carpeta y sus subcarpetas.
  - Se compara en tres pasos para leer lo mínimo: nombre y tamaño, el principio y el final, y solo
    entonces el archivo entero (huella xxh3 de 128 bits).
  - Quitando «Mismo nombre» busca copias aunque se llamen distinto.
  - Grupos ordenados por el espacio que se recuperaría. «Dejar la más antigua / la más reciente»
    marca las demás y se mandan a la Papelera; nunca se marcan todas las copias de un grupo.
- **Teléfono por la red local** (menú «•••» → «Teléfono (red local)…»), en los dos sentidos:
  - Al activarlo, el explorador abre una página web en tu red Wi‑Fi y enseña un **código QR**.
  - El móvil lo escanea (o escribe la dirección), elige fotos, vídeos o lo que sea y se ven llegar
    con su progreso. Nada pasa por internet ni hace falta instalar una app.
  - Se guardan en `Descargas\Del teléfono` o en la carpeta que estés viendo
    («Usar la carpeta actual»). Nunca se pisa un archivo: «foto (2).jpg».
  - La dirección lleva un código aleatorio: sin él responde «no encontrado». Solo funciona mientras
    está activado («Dejar de recibir» lo apaga). La primera vez Windows puede preguntar si permite
    el acceso a la red: hay que aceptar en redes **privadas**.
  - **Del PC al teléfono**: clic derecho en archivos → «Enviar al teléfono». Aparecen en la misma
    página, sección «Desde el PC», para descargarlos.
- **Red** (barra lateral): los equipos que anuncia la red y los que ya visitaste. Abrir
  `\\equipo` muestra sus carpetas compartidas como subcarpetas (sin las administrativas `C$`…).
  «Conectarse a un servidor…» (Ctrl+K) abre la hoja de ir a la carpeta con `\\` para escribir
  `\\NAS`, `\\192.168.0.10` o `\\equipo\carpeta`.
- **Vista previa de carpetas**: el panel derecho lista lo que hay dentro.
- **Diario USN de NTFS** (sin permisos de administrador): al abrir solo se releen las carpetas que
  cambiaron con la app cerrada; si no se puede, se recorre la unidad como antes.
- **Indexar desde la MFT** (Configuración → Búsqueda → «Indexar ahora»): lee la tabla maestra de
  NTFS como Everything en vez de listar carpeta a carpeta. Windows pide permiso de administrador
  una vez: lo hace un ayudante (`lince --indice-mft`) que deja los índices donde los busca el
  explorador, con la marca del diario para seguir al día sin volver a recorrer.
- **Pestañas** (Ctrl+T / Ctrl+W / Ctrl+Tab), historial atrás/adelante (también con los botones
  laterales del ratón) y subir (Alt+↑). Clic derecho en una pestaña: **fijarla** (queda a la
  izquierda, estrecha, solo con el icono, y no se cierra sin querer), **cambiarle el nombre**
  (también con doble clic) y «Cerrar las demás». Se **reordenan arrastrándolas**. Todo se recuerda
  al volver a abrir.
- **Ir a la carpeta** (Ctrl+L o Ctrl+Mayús+G, o clic en el título): una hoja donde escribir una
  ruta (admite `%VARIABLES%`) o un comando (`cmd`, `code .`), que se ejecuta en la carpeta actual.
- **Búsqueda** con barra de alcance, como en el Finder:
  - *Este equipo*: todas las unidades indexadas.
  - *«Carpeta»* (por defecto): la carpeta y sus subcarpetas. Con índice busca mientras escribes; sin
    índice (unidades de red o extraíbles), Intro recorre el disco en paralelo.
  - *Solo esta carpeta*: filtra al instante lo que se ve.
  - Varias palabras (todas deben aparecer), `"frase exacta"`, `a|b`, comodines `*` y `?`,
    `ext:pdf,docx`, `-excluir`. No distingue mayúsculas ni acentos. Los resultados salen por
    relevancia.
- **Búsqueda avanzada** (Ctrl+Mayús+F o «Filtros» en la barra de alcance): menús de **tipo**,
  **tamaño** y **fecha** y campos **contiene** y **ruta**. Cada control escribe su filtro en el
  cuadro de búsqueda, que siempre muestra la búsqueda completa y se puede escribir a mano:
  - `tipo:imagen|video|audio|documento|pdf|hoja|presentacion|texto|codigo|comprimido|programa|fuente|3d|carpeta|archivo`
  - `tamaño:>100mb`, `<1mb`, `1mb..10mb`, `vacío`, `grande`, `gigante`…
  - `fecha:hoy`, `ayer`, `7d`, `3m`, `2024`, `2024-05`, `03/05/2024`, `>2024-01-15`, `2023..2024-03`
  - `ruta:proyectos`, `re:^IMG_\d{4}` (expresión regular sobre el nombre)
  - `contiene:"texto"`: dentro de archivos de texto (UTF-8 o UTF-16) y de Word, Excel, PowerPoint
    y OpenDocument; los binarios se saltan.
  - El nombre lo resuelve el índice; tamaño, fecha y contenido se comprueban después en todos los
    núcleos. Con filtro de fecha en «Este equipo», los candidatos salen del diario USN (como
    `dm:today` en Everything). Con fecha o tamaño se ordena por lo más reciente o lo más grande.
  - **Búsquedas guardadas** en la barra lateral («Guardar búsqueda»), como las carpetas
    inteligentes del Finder.
  - Desde la línea de comandos: `lince.exe "D:\Carpeta" --buscar factura`.
- **Etiquetas de color** (rojo, naranja, amarillo, verde, azul, morado, gris):
  - Se ponen desde el botón de etiqueta o el menú contextual.
  - Se ven como puntos junto al nombre.
  - Clic en una etiqueta de la barra lateral para ver todo lo que la lleva.
- Orden natural como el del Explorador (`foto2` antes que `foto10`, la ñ después de la n), carpetas
  primero. Los nombres que empiezan por punto se tratan como ocultos, como en el Finder (Ctrl+H los
  muestra).
- **Selección** con clic, Ctrl, Mayús, flechas (en la vista de iconos también izquierda/derecha),
  Inicio/Fin, RePág/AvPág, Ctrl+A y «tipo a tipo».
- **Archivos**:
  - Abrir y «Abrir con…».
  - Copiar/cortar/pegar compatibles con el Explorador (Ctrl+C/X/V).
  - Renombrar en línea (F2) y nueva carpeta (Ctrl+Mayús+N).
  - Papelera (Supr) y eliminar permanentemente con confirmación (Mayús+Supr).
  - Copiar ruta, Propiedades, terminal, mostrar en el Explorador de Windows.
  - **Cambiar el nombre de varios** (F2 con varios seleccionados): reemplazar texto, añadir delante
    o detrás, nombre nuevo con números; se ve el resultado y se avisa de los choques antes de aplicar.
  - **Más opciones de Windows…** (o Mayús+clic derecho, Mayús+F10): el menú contextual completo de
    Windows, con 7-Zip, Git, etc.
  - **Arrastrar** archivos a otras aplicaciones (correo, chats, el Explorador) y desde ellas.
  - **Tamaño de carpetas** bajo petición (Ctrl+Mayús+S), en paralelo; luego se ordena por tamaño.
- **Deshacer y rehacer** (Ctrl+Z / Ctrl+Y) de copiar, mover, cambiar nombres (también en bloque) y
  crear carpetas. Lo que va a la Papelera se recupera desde la Papelera.
- **Cola de operaciones**: copiar y mover (pegar, soltar, vista doble) van a una cola propia con
  su panel abajo a la derecha: progreso, velocidad, tiempo restante, **pausa** y cancelar.
  - Los conflictos se preguntan en el panel: Reemplazar, Omitir o Conservar ambos («x - copia»),
    con «Hacer lo mismo con los demás».
  - Copia con `CopyFileExW` (sin caché para archivos de más de 256 MB); mover en la misma unidad es
    un cambio de nombre instantáneo. Se puede deshacer.
  - Primero se recorre lo que hay que copiar; los archivos pequeños (hasta 8 MB) se copian en
    paralelo (16 a la vez en SSD, 1 en discos mecánicos, 4 en red) y los grandes de uno en uno:
    miles de archivos pequeños van unas 12 veces más rápido que con el motor de Windows.
  - **Papelera propia**: lo borrado se mueve a la `$Recycle.Bin` de su unidad con el mismo formato
    que usa Windows (la Papelera del escritorio lo ve y lo restaura); lo que no se puede así (redes,
    unidades sin Papelera) lo hace el motor de Windows. Se puede deshacer con Ctrl+Z.
- **Vista previa**:
  - **Panel a la derecha** (Alt+P), como en Reeder: imagen grande, vídeo con fotogramas que se
    mueven solos (y se recorren moviendo el ratón), texto, propiedades (dimensiones, duración,
    cámara, artista…) y botones Abrir / Abrir con / Mostrar.
  - **Vista rápida** con Espacio, como Quick Look; ← → pasan al siguiente.
    - **Vídeo y audio con sonido**: el reproductor de Windows (Media Foundation, los mismos formatos
      que Películas y TV, con aceleración por hardware) dentro de la vista rápida, con
      reproducir/pausa (K o clic en el vídeo), barra para moverse, tiempo, silencio y volumen.
    - **Comparar dos archivos**: con dos elegidos, Espacio los pone lado a lado y dice si son
      idénticos byte a byte; si son texto, alinea las líneas y marca las distintas (rojo lo que
      solo está en el primero, verde lo que solo está en el segundo).
    - El **texto se puede seleccionar y copiar** (también en el panel derecho).
  - **PDF** página a página con el motor de Windows (RePág/AvPág, Ctrl+rueda, ‹ ›) y **Word,
    Excel, PowerPoint y OpenDocument** como texto. `contiene:` también busca dentro de los PDF.
  - **Vídeo al pasar el ratón** por encima en las dos vistas.
  - **Código con colores** (palabras clave, cadenas, comentarios, números, tipos y etiquetas) en
    unas 40 extensiones: Rust, C/C++, C#, Java, Go, JavaScript/TypeScript, Python, HTML/XML, CSS,
    JSON, YAML, TOML/INI, SQL, PowerShell, Batch, Shell, Lua…
  - **Fuentes** (.ttf, .otf, .ttc): una hoja de muestra con el alfabeto, las cifras y una frase a
    varios tamaños, sin instalar la fuente.
  - **Modelos 3D** (.stl y .obj) sombreados; al pasar el ratón por encima se giran.
- **Vista doble** (Ctrl+D): dos carpetas una al lado de la otra; F6 cambia de lado. Arrastrar de un
  lado al otro mueve (misma unidad) o copia (otra unidad). Mayús+F5 copia y Mayús+F6 mueve lo
  elegido al otro lado.
  - **Comparar los dos lados** (Mayús+F2): marca en color lo que solo está en un lado, lo más nuevo,
    lo más viejo y lo de distinto tamaño (fechas con 2 s de margen, por FAT y redes). «Comparar
    contenido» lee los que parecen iguales para encontrar los que no lo son; «Seleccionar lo
    distinto» deja listo para copiarlo al otro lado.
  - **Sincronizar los dos lados** (Ctrl+Mayús+Y o «Sincronizar…» al comparar): de izquierda a
    derecha, al revés o en los dos sentidos, con todas las subcarpetas. Antes de empezar enseña lo
    que va a copiar. Lo que es más nuevo en el destino se deja; en **modo espejo** se reemplaza y
    lo que sobra va a la Papelera. Se hace con la cola de operaciones.
- **Paleta de comandos** (Ctrl+P o F1; Ctrl+Mayús+P solo órdenes), como Spotlight: órdenes,
  favoritos, unidades, carpetas recientes y archivos de todo el índice, primero los personales.
  **Ctrl+Alt+Espacio** la abre desde cualquier aplicación.
- La carpeta abierta se **actualiza sola** cuando algo cambia en el disco.
- **Este equipo** (Ubicaciones, o `shell:MyComputerFolder` / «este equipo» en la barra de
  dirección): las unidades con su espacio y las carpetas del usuario.
- **Papelera** (Ubicaciones, o «papelera»): lo borrado de todas las unidades, con la ubicación
  original en la columna Carpeta y lo último primero. **Restaurar**, **Eliminar** (para siempre,
  con confirmación) y **Vaciar la Papelera**; la vista rápida y copiar usan el archivo borrado.
- **Segundo plano**: al cerrar la ventana se queda escondido (sin botón en la barra de tareas)
  y devuelve casi toda la memoria; volver a abrirlo tarda lo que tarda en verse la ventana.
  Ctrl+Q o «Salir del todo» lo cierra de verdad; se puede apagar en Configuración › Sistema.
  Tras 15 s sin tocarlo también devuelve la memoria que no usa.
- **Configuración** (Ctrl+, o menú «•••»), como los Ajustes de macOS, en pestañas:
  - *General*: apariencia, vista por defecto, ocultos, barra lateral, panel de vista previa.
  - *Búsqueda*: indexar las unidades, minutos para soltar el índice de memoria, indexar desde la
    MFT, alcance por defecto.
  - *Teléfono*: carpeta donde se guarda lo que llega.
  - *Atajos*: todos los atajos se pueden cambiar (clic y pulsar la combinación; «+» añade otra,
    ✕ la quita, ↺ vuelve a la de siempre). Si una combinación ya la usaba otra orden, se le quita
    y se avisa. Solo se guardan los cambios, en `shortcuts` de config.json.
  - *Sistema*: quedarse en segundo plano al cerrar, «Abrir en Lince» en el menú contextual de
    Windows, **Win+E abre este explorador** (en «Este equipo») y **abrir las carpetas con este
    explorador** por defecto. Solo toca `HKEY_CURRENT_USER` y se deshace desmarcando.
    Los diálogos de Abrir y Guardar de otras aplicaciones siguen siendo los de Windows.
- **Una sola ventana**: abrir otra carpeta (desde el menú contextual o la línea de comandos) la
  manda al explorador ya abierto en una pestaña nueva.
- Preferencias y pestañas en `%APPDATA%\Lince\config.json`; etiquetas en `etiquetas.json`.
- **Accesibilidad**: la interfaz se expone a los lectores de pantalla (Narrador, NVDA) con
  AccessKit.
