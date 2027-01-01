# Arquitectura


```
src/
  main.rs            argumentos y la ventana sin marco
  gfx/               ventana propia: winit + egui-winit + Direct3D 11 (arranque con WARP, la
                     tarjeta después); egui.hlsl compilado a .cso con compilar.py
  settings.rs        preferencias y sesión
  app/
    keymap.rs        atajos de teclado configurables
    sync.rs          sincronizar los dos lados de la vista doble
    highlight.rs     colores del código en la vista previa
    mod.rs           estado, mensajes de los hilos, acciones
    tab.rs           una pestaña: elementos, orden, filtro, selección
    ui.rs            todo lo que se dibuja (estilo macOS: colores, barras, vistas) y el teclado
    panels.rs        panel de vista previa, vista rápida y vídeo bajo el ratón
    look.rs          reproductor y comparar dos archivos en la vista rápida
    compare.rs       comparar los dos lados de la vista doble
    archedit.rs      pegar, crear, renombrar y quitar dentro de un comprimido
    places.rs        «Este equipo» y la Papelera
    background.rs    segundo plano al cerrar y devolver memoria
    split.rs         vista doble
    diskmap.rs       mapa de uso del disco
    dupes.rs         duplicados
    phone.rs         ventana del teléfono (QR, enviar y recibir)
    opsui.rs         panel de la cola de operaciones
    prefs.rs         ventana de Configuración
    sheets.rs        «Comprimir…» y la petición de contraseña
    palette.rs       paleta de comandos
    bulk.rs          cambiar el nombre de varios
    undo.rs          deshacer y rehacer
  core/              lógica pura, con pruebas
    entry.rs         una entrada de carpeta (40 bytes + nombre)
    natsort.rs       orden natural del Explorador, con acentos y ñ
    query.rs         qué nombres coinciden con una búsqueda
    format.rs        tamaños y fechas como los muestra Windows
    linediff.rs      diferencias línea a línea
  archive/           comprimidos: listar, leer por partes, extraer, comprimir (ZIP/7z), contraseñas
    edit.rs          cambiar ZIP, 7z y tar (añadir, quitar, renombrar, carpetas)
    iso.rs           lector propio de ISO 9660 + Joliet
  lan.rs             servidor HTTP de la red local (subir y bajar archivos con el teléfono)
  ops.rs             cola de copiar y mover (CopyFileExW, en paralelo los pequeños, pausa, conflictos)
  search/
    index.rs         índice de nombres de una unidad entera (recorriendo o desde la MFT)
    service.rs       mantiene los índices al día
    walk.rs          búsqueda recorriendo el disco
  win/               todo lo que habla con Windows
    listing.rs       listar carpetas (FindFirstFileExW con búfer grande)
    icons.rs         iconos, iconos grandes y miniaturas del shell, en dos hilos propios
    preview.rs       vista previa: imagen, fotogramas de vídeo (Media Foundation), texto, propiedades
    shellmenu.rs     menú contextual de Windows y arrastrar hacia otras aplicaciones (OLE)
    window.rs        esquinas redondeadas, sombra y atajo global
    shell.rs         abrir, Propiedades, copiar/mover/borrar con el motor de Windows
    trash.rs         Papelera propia ($Recycle.Bin con el formato de Windows): mandar, listar, restaurar
    player.rs        reproductor de vídeo y audio (MFPlay)
    clipboard.rs     portapapeles de archivos (CF_HDROP) compatible con el Explorador
    drives.rs        unidades
    usn.rs           diario de cambios de NTFS y lectura de la MFT
    fontview.rs      hoja de muestra de una fuente (GDI, sin instalarla)
    model3d.rs       modelos STL y OBJ dibujados por software
    pdf.rs           páginas de PDF (Windows.Data.Pdf)
    network.rs       equipos de la red y sus carpetas compartidas
    registry.rs      menú contextual, Win+E y explorador por defecto (HKCU)
    instance.rs      una sola instancia (tubería con nombre)
```

**El índice**: un nodo por archivo o carpeta en arreglos paralelos —
carpeta padre, id de nombre, atributos: 9 bytes por entrada. Cada nombre distinto se guarda una
vez. Buscar compara cada nombre distinto una sola vez y después recoge las entradas que lo llevan,
las dos fases en todos los núcleos. Se construye recorriendo la unidad en paralelo con prioridad de
CPU baja, se guarda en `%LOCALAPPDATA%\Lince\indices\` (al abrir se puede buscar al
instante) y un vigilante recursivo anota las carpetas que cambian para volver a listarlas cada
segundo.

**Ningún trabajo de disco en el hilo de la ventana**: listar, buscar, leer iconos, abrir archivos y
copiar corren en hilos y vuelven como mensajes. Un listado de miles de archivos se ve en cuanto
llega el primer lote.

## Pruebas

```
cargo test --release
```

Cubren el orden natural, las búsquedas (palabras, acentos, comodines, extensiones, exclusiones,
relevancia) y el índice: construir, buscar dentro de una carpeta, borrar y crear archivos y
carpetas y ponerse al día, buscar dentro de una carpeta oculta, guardar y cargar. También el
cambio de nombre en bloque (nombres y choques), la búsqueda avanzada (filtros, tamaños, fechas,
frases, regex, editar filtros en el texto), buscar dentro de archivos (texto partido entre bloques,
UTF-16, binarios, .docx), los comprimidos (ZIP, tar.gz e ISO hechos en la prueba: rutas virtuales,
listar, buscar, abrir y extraer por partes; nombres peligrosos), el mapa del disco (reparto de
áreas y análisis), los duplicados (mismo tamaño pero distinto contenido no cuenta), la recepción
por red (una subida y una descarga HTTP reales, el código de acceso y los nombres), 7z y
contraseñas (ZIP y 7z cifrados: sin contraseña, con una mala y con la buena), la cola de
operaciones (copiar, mover y conflictos), el índice desde registros de la MFT (desordenados,
huérfanos, ciclos, enlaces), las rutas de red, el registro (en una clave de prueba), la cadena de la vista
de columnas, deshacer (intercambios y mayúsculas), la paleta
(coincidencias y orden de archivos), las etiquetas, la configuración y la reducción de fotogramas
de vídeo. Y lo nuevo: cambiar ZIP, 7z, tar, tar.gz y tar.bz2 (añadir, quitar, renombrar, carpetas
y choques de nombres), el formato `$I` de la Papelera de Windows, las marcas al comparar los dos
lados y las diferencias línea a línea.

## Organizar, estante, reglas, versiones y bóvedas

- `src/rules.rs`: las reglas automáticas (un `notify` por carpeta vigilada; cada archivo se mueve
  cuando deja de crecer y nadie lo tiene abierto) y «Organizar» (una subcarpeta por tipo).
- `src/app/shelf.rs`: el estante. Se guarda en `estante.json`; arrastrar desde él usa
  `shellmenu::drag_out_any`, que acepta archivos de carpetas distintas.
- `src/win/versions.rs`: versiones anteriores del Historial de archivos (la carpeta `Data` del
  destino, con la fecha UTC en el nombre) y de las instantáneas (`HarddiskVolumeShadowCopyN`, del
  volumen con el mismo número de serie).
- Bóvedas: un 7z con AES-256 y cabeceras cifradas, con la extensión `.lvault` (`archive::VAULT_EXT`).
  Se cambian por dentro como cualquier 7z (`archive::edit`, que ahora conserva la contraseña), y
  `archive::lock` olvida la contraseña y borra lo que se sacó al temporal.
- `src/app/tools2.rs`: las ventanas de todo lo anterior.

## Acciones contextuales, identidad de carpetas y Lince Mini

- `src/app/smart.rs`: qué es lo elegido (`Smart`: imágenes, un comprimido o un proyecto) y sus
  acciones, en el menú contextual y en el botón de la barra de comandos; también sus ventanas
  (herramientas de imagen, metadatos, Git, «Personalizar carpeta») y el fondo de la carpeta. Lo
  elegido se recuerda entre fotogramas para no mirar el disco en cada uno.
- `src/imgtools.rs`: convertir, redimensionar, comprimir y quitar metadatos (crate `image`; el JPEG y
  el PNG se limpian sin volver a comprimir). Siempre escribe un archivo nuevo al lado.
- `src/win/props.rs`: metadatos con el sistema de propiedades de Windows (lo mismo que ve el
  Explorador). `src/win/devtools.rs`: tipo de proyecto, `git status`/`git diff` y el editor instalado.
- `archive::verify` lee todo el comprimido comprobando cada archivo; `archive::extract_here` extrae a
  una carpeta temporal al lado y luego mueve lo extraído con nombres libres.
- `src/identity.rs`: el estilo de cada carpeta (`carpetas.json`). `IconKey::for_entry` da
  `IconKey::Styled(spec)` a las carpetas con estilo y el hilo de iconos las dibuja con resvg (carpeta
  de color, imagen propia e insignia de Material Icon Theme). No se guardan en la caché de iconos.
- `src/app/mini.rs`: Lince Mini. Es la misma ventana: el atajo global guarda su posición
  (`window::placement`), la pone pequeña y encima de todo junto al ratón (`window::enter_mini`) y
  `draw` pinta solo la ventanita. Al cerrar (Esc, perder el foco, soltar lo arrastrado en otro
  programa) `window::leave_mini` la deja como estaba; si estaba escondida vuelve a segundo plano.

## Capturas para la documentación

Las capturas de `docs/capturas/` se hacen sin tocar el ratón ni el teclado: con la variable
`LINCE_CAPTURAS` el explorador hace solo los pasos que diga (`src/app/demo.rs`), separados por `;`:

- `sel:a.jpg|b.jpg` elige archivos de la carpeta abierta.
- `act:NOMBRE` abre una herramienta: `vistazo`, `mapa`, `duplicados`, `doble`, `comparar`,
  `sincronizar`, `telefono`, `telefono_qr`, `avanzada`, `comprimir`, `renombrar`, `tamaños`,
  `etiqueta0`…`etiqueta6`, `estante`, `reglas`, `versiones`, `boveda`, `cerrar_boveda`, `organizar`,
  `imagen0`…`imagen3` (convertir, redimensionar, comprimir, quitar metadatos), `metadatos`, `git`,
  `git_cambios`, `personalizar`, `mini`, o cambia de vista (`lista`, `iconos`, `columnas`, `galeria`).
- `estante+:RUTA|RUTA` deja esas rutas en el estante; `clave:BÓVEDA|contraseña` la abre sin escribirla.
- `estilo:CARPETA|color=RRGGBB|badge=nombre|icon=RUTA|bg=RRGGBB|bgimg=RUTA` personaliza una carpeta.
- `mini_dir:RUTA` y `mini:texto`: qué carpeta muestra Lince Mini y qué se escribe en su búsqueda.
- `menu:NOMBRE` abre un menú (`herramientas`, `mas`, `nuevo`, `ordenar`, `ver`, `vermas`, `contextual`).
- `buscar:texto`, `paleta:texto`, `dir:texto` (barra de direcciones), `ajustes:N` (pestaña de
  Configuración), `pestaña:RUTA`, `activa:N`, `ir:RUTA` y `espera:N` (fotogramas).

Por ejemplo, con `EXPLORADOR_CONFIG` apuntando a una carpeta de configuración de prueba:

```
set LINCE_CAPTURAS=pestaña:D:\Demo\b;activa:0;act:doble;act:comparar
lince.exe D:\Demo\a
```

Sin la variable no hace nada. Con ella la ventana se enseña sin activarse, para no quitarle el foco
(ni las teclas) a lo que se esté usando mientras se hacen las capturas.
