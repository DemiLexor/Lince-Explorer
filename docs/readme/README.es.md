<p align="center">
  <a href="../../README.md">English</a> ·
  <b>Español</b> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.uk.md">Українська</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: un explorador de archivos de código abierto para Windows, escrito en Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Un explorador de archivos para Windows que nunca espera al disco.</b><br>
  Búsqueda instantánea, pestañas, doble panel, archivos comprimidos que se abren como carpetas y vista previa con <kbd>Espacio</kbd>.<br>
  Se parece al Finder de macOS. Escrito desde cero en Rust. De código abierto.
</p>

<p align="center"><sub>Desarrollado por <b>CloudBird Technologies</b> · Creado por <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>para abrir una carpeta de 100.000 archivos<br><sub>0,18 s en un arranque en frío</sub></td>
    <td align="center" width="25%"><h3>12×</h3>más rápido al copiar 10.000 archivos pequeños<br><sub>2,4 s; el motor de Windows: 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>para enviar 20.000 archivos a la Papelera<br><sub>el motor de Windows: 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>para buscar por nombre entre 2,3 millones de archivos<br><sub>con su propio índice de tus unidades</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Descargas" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 y 11, x64 y ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Escrito en Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licencia MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Descargar para Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Descargar para Windows en ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Compilar desde el código fuente" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Un instalador para Windows 10 y 11 que no pide permisos de administrador. ¿Prefieres no instalar nada? Descarga el <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">zip portable</a>.</sub>
</p>

> [!NOTE]
> **La interfaz de la aplicación está en español; la traducción a otros idiomas está prevista.** Esta página está disponible en 23 idiomas.
> Es posible que Windows SmartScreen muestre "Windows protegió tu PC" la primera vez, porque la aplicación aún no tiene firma de código: haz clic en
> **Más información** y luego en **Ejecutar de todas formas**.

## Novedades de la 0.1.13

- **Lince Mini**: pulsa <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espacio</kbd> en cualquier programa, busca un archivo y arrástralo directo a Premiere, Blender o tu editor de código.
- **Acciones según lo que eliges**: imágenes (convertir, redimensionar, comprimir, metadatos, comparar), comprimidos (ver dentro, extraer aquí, comprobar) y proyectos de código (terminal, editor, estado de Git y cambios).
- **Identidad de carpetas**: dale a una carpeta su propio color, insignia, icono y fondo.

La lista completa está en [CHANGELOG.md](../../CHANGELOG.md).

## Funciones

### Se ve y se siente como Windows 11

Las pestañas van arriba del todo, la barra de herramientas ocupa todo el ancho de la ventana y la barra lateral reúne tus favoritos, las unidades (con una barra que muestra cuánto están llenas), la red y las etiquetas de color. Modo claro, modo oscuro o el que use Windows.

**Barra de direcciones.** Haz clic en el nombre de la carpeta (o pulsa <kbd>Ctrl</kbd>+<kbd>L</kbd>) y escribe una ruta. Se despliegan tus carpetas recientes y, mientras escribes, te sugiere las subcarpetas que coinciden: <kbd>↑</kbd>/<kbd>↓</kbd> para elegir, <kbd>Tab</kbd> para completar, <kbd>Intro</kbd> para ir. También acepta `%VARIABLES%`, rutas de red y comandos como `cmd` o `code .`.

![Barra de direcciones con carpetas recientes y sugerencias](../capturas/barra-direcciones.png)

**Barra de comandos.** Nueva carpeta o documento de texto, cortar, copiar, pegar, renombrar, compartir y eliminar, además de los menús **Ordenar** y **Vista**. Lo que seleccionas añade sus propias acciones, como en Windows: *Establecer como fondo de escritorio* y *Girar a la izquierda/derecha* para imágenes, *Extraer todo* para archivos comprimidos.

![Barra de comandos con el menú Ordenar](../capturas/barra-comandos.png)

### Cuatro formas de ver una carpeta

**Lista** con columnas que se pueden ordenar y redimensionar, y el panel de detalles a la derecha.

![Vista de lista con el panel de detalles](../capturas/principal.png)

**Iconos** con miniaturas reales: fotos, vídeos, PDF, documentos de Office y modelos 3D. Cada archivo conserva su icono o miniatura de siempre, con un pequeño distintivo en la esquina que te dice su tipo de un vistazo (más de 1.100 extensiones, al estilo de Material Icon Theme).

![Iconos con miniaturas y distintivos de tipo de archivo](../capturas/iconos.png)

**Tamaños de icono como en Windows**: extragrandes, grandes, medianos y pequeños, desde el menú Vista, o cualquier tamaño intermedio con <kbd>Ctrl</kbd> + rueda del ratón o con el control deslizante de la barra de estado.

![Iconos extragrandes y el menú Vista](../capturas/tamanos-iconos.png)

**Columnas**, como en el Finder de macOS: cada carpeta se abre en la columna siguiente y la última muestra la vista previa del archivo.

![Vista de columnas con la vista previa de un JSON](../capturas/columnas.png)

**Galería**: una vista previa grande arriba y una tira de miniaturas abajo, para recorrer fotos con <kbd>←</kbd> y <kbd>→</kbd>.

![Vista de galería](../capturas/galeria.png)

### Vista previa de casi todo, sin abrir otra app

El panel de detalles muestra el archivo y <kbd>Espacio</kbd> lo abre en grande (Vista rápida). No hace falta instalar ningún otro programa.

**Modelos 3D** (glTF/GLB, FBX, 3MF, STL y OBJ) que giran al mover el ratón sobre ellos. Los archivos 3MF de Bambu Studio, PrusaSlicer o Cura muestran la imagen que llevan dentro.

![Un modelo 3D en el panel de detalles](../capturas/modelo-3d.png)

**PDF** con todas sus páginas, además de Word, Excel y PowerPoint.

![Un PDF en el panel de detalles](../capturas/pdf.png)

**Vídeo y audio** se reproducen con sonido; en la vista de iconos, al pasar el ratón sobre un vídeo lo vas recorriendo, como en YouTube.

![Un vídeo en el panel de detalles](../capturas/video.png)

**Código con colores de sintaxis** (unos 30 lenguajes) y texto, en el panel o con <kbd>Espacio</kbd>.

![Vista rápida de un archivo JavaScript](../capturas/vista-rapida-codigo.png)

**Fuentes** sin instalarlas, con su nombre y su autor.

![Vista previa de una fuente](../capturas/fuente.png)

### Los archivos comprimidos se abren como carpetas

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) e ISO se abren con doble clic y se recorren como cualquier carpeta, con miniaturas y vistas previas dentro. ZIP, 7z y tar se pueden modificar por dentro: pegar, renombrar, eliminar o añadir una carpeta. Los archivos con contraseña la piden una sola vez.

![Dentro de un ZIP, con miniaturas](../capturas/zip.png)

Los RAR se leen con un lector escrito en Rust; no hace falta WinRAR.

![Dentro de un RAR, con la vista previa de un código](../capturas/rar.png)

**Comprimir** en ZIP o 7z, con contraseña AES-256 opcional.

![Comprimir tres fotos](../capturas/comprimir.png)

### Búsqueda

**Búsqueda instantánea** en unidades enteras: Lince mantiene su propio índice de nombres de archivo (como Everything) y lo actualiza a partir del diario de cambios de NTFS. Busca en esta carpeta, en sus subcarpetas o en todas partes.

![Resultados de búsqueda](../capturas/buscar.png)

**Búsqueda avanzada** con el botón de filtro del cuadro de búsqueda (o <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>F</kbd>): tipo, tamaño, fecha, ruta, texto dentro de los archivos y expresiones regulares, como chips en los que haces clic o como palabras que escribes (`tipo:imagen tamaño:>60kb`). Guarda una búsqueda y se queda en la barra lateral.

![Búsqueda avanzada con filtros](../capturas/busqueda-avanzada.png)

### Herramientas

Todas están a un clic en el menú **Herramientas** (la llave inglesa), cada una con una línea que explica lo que hace.

![El menú Herramientas](../capturas/herramientas.png)

**Doble panel y comparación.** Dos carpetas una al lado de la otra (<kbd>Ctrl</kbd>+<kbd>D</kbd>), para copiar o mover entre ellas. *Comparar* marca lo que solo está en un lado o es distinto.

![Comparando dos carpetas](../capturas/comparar.png)

**Sincronizar** en un paso: de izquierda a derecha, de derecha a izquierda, en ambos sentidos o en espejo. Muestra lo que se va a copiar antes de hacerlo.

![Sincronizar dos carpetas](../capturas/sincronizar.png)

**Buscador de duplicados**: archivos con el mismo nombre, tamaño y contenido, agrupados según el espacio que recuperarías. Conserva la copia más antigua o la más reciente y envía el resto a la Papelera.

![Duplicados](../capturas/duplicados.png)

**Mapa de uso del disco**: rectángulos tan grandes como lo que ocupan, coloreados por tipo y con leyenda. Haz clic en una carpeta para entrar.

![Mapa de uso del disco](../capturas/mapa.png)

**Tamaños de carpeta** bajo demanda en la lista (<kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>S</kbd>).

![Tamaños de carpeta en la lista](../capturas/tamanos-carpetas.png)

**El móvil por wifi.** Escanea el código QR con el móvil y envía fotos y vídeos al PC, o elige archivos del PC para descargarlos en el móvil. Nada pasa por internet y no hace falta ninguna app en el móvil.

![Recibir archivos desde el móvil](../capturas/telefono.png)

**Etiquetas de color** para cualquier archivo o carpeta, listadas en la barra lateral para ver todos los archivos que tienen una etiqueta.

![Etiquetas de color](../capturas/etiquetas.png)

**Renombrado masivo** (<kbd>F2</kbd> con varios archivos seleccionados): buscar y reemplazar, añadir delante o detrás, numerar, con una vista previa de cada nombre nuevo.

![Renombrado masivo](../capturas/renombrar.png)

### Ordenar y proteger

**Organizar** (barra de comandos, junto a Ordenar y Vista): crea una carpeta por tipo de archivo y mete en ella los archivos sueltos, por extensión (`pdf`, `html`, `jpg`…) o por tipo (Imágenes, Documentos, Vídeos, Código, Modelos 3D…). Ves todas las carpetas antes de que se mueva nada, lo que aún se está descargando o está abierto se queda donde está, y <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo devuelve todo.

![Organizar una carpeta por tipo de archivo](../capturas/organizar.png)

**Estante** (<kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>E</kbd>, o arrastra archivos encima): una bandeja para archivos de carpetas distintas. Luego los copias o mueves todos a la carpeta en la que estás, o los arrastras juntos a cualquier programa.

![El estante con archivos de varias carpetas](../capturas/estante.png)

**Reglas automáticas**: «lo que llegue a Descargas, si es PDF, a Documentos\PDF\\{año}». Cada archivo se mueve cuando termina de descargarse, mientras Lince está abierto o en segundo plano; una regla también puede copiar en vez de mover, fijarse en parte del nombre y aplicarse a lo que ya hay. Cada movimiento se puede deshacer.

![Reglas automáticas](../capturas/reglas.png)

**Bóveda cifrada** (Nuevo › Bóveda cifrada): una carpeta protegida con contraseña que se abre como cualquier otra, con vista previa, arrastrar y soltar y cambiar nombres dentro. Cerrada, su contenido y hasta los nombres de los archivos están cifrados (AES-256). Se cierra sola cuando Lince pasa a segundo plano, y lo que se abrió desde ella se borra de la carpeta temporal. Es un archivo 7z normal, así que 7-Zip también la abre con la contraseña.

![Dentro de una bóveda abierta](../capturas/boveda.png)

**Versiones anteriores** de un archivo (clic derecho › Versiones anteriores): las copias que Windows ya guarda, del Historial de archivos y de las instantáneas de volumen. Abre una, guárdala junto al archivo o restáurala (la actual va a la Papelera). Si Windows no está guardando copias, te explica cómo activar el Historial de archivos.

![Versiones anteriores de un archivo](../capturas/versiones.png)

### Lince Mini

Pulsa <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espacio</kbd> mientras editas un vídeo, modelas en Blender o escribes código: aparece una ventanita de Lince junto al ratón, encima de todo. Escribe para buscar un archivo (o explora desde el estante, tus carpetas recientes y los lugares) y arrástralo directo al programa que estabas usando. Sin cambiar de ventana, sin abrir el explorador entero y sin perder el hilo. <kbd>Ctrl</kbd>+clic elige varios para arrastrarlos juntos, <kbd>Intro</kbd> abre, <kbd>Ctrl</kbd>+<kbd>Intro</kbd> muestra el archivo en Lince completo, y <kbd>Esc</kbd> o hacer clic en cualquier otro sitio lo deja todo como estaba.

![Lince Mini](../capturas/mini.png)

### Acciones según lo que eliges

El clic derecho (o el botón que aparece en la barra de comandos) pone arriba lo que tiene sentido para lo elegido, sin submenús y sin opciones que no sirven:

- **Imágenes**: convertir a PNG, JPG, WebP, BMP, TIFF o GIF; redimensionar por porcentaje o a un tamaño máximo; comprimir como JPG; editar título, autores, etiquetas, comentarios y clasificación; quitar los datos de la cámara, el GPS y demás metadatos sin volver a comprimir; comparar dos una al lado de la otra. Siempre se crea un archivo nuevo junto al original, y <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo quita.
- **Comprimidos**: ver lo que hay dentro, extraer aquí (sin carpeta de más), extraer en una carpeta y comprobar que no esté dañado.
- **Proyectos de código** (Rust, Node.js, Python, .NET, Go, Unity… o cualquier repositorio Git): abrir una terminal, abrir la carpeta en VS Code, Cursor, VSCodium o Zed, ver el estado de Git (rama, archivos cambiados, último commit) y los cambios, con colores.

![Acciones de imagen en la barra de comandos](../capturas/acciones-imagen.png)

![Redimensionar tres fotos a la vez](../capturas/redimensionar.png)

![Acciones de un comprimido](../capturas/acciones-zip.png)

![Cambios de Git de un proyecto](../capturas/git.png)

### Tus carpetas, a tu manera

**Personalizar carpeta** (clic derecho en una carpeta): un color, una insignia (imágenes, música, código, Git, Blender, un candado…), tu propia imagen como icono, y un color o una imagen de fondo al abrirla. Lo guarda Lince, así que funciona en cualquier unidad, no toca la carpeta ni su `desktop.ini`, y sigue a la carpeta cuando le cambias el nombre.

![Carpetas con sus propios colores e insignias](../capturas/identidad.png)

![Personalizar carpeta](../capturas/personalizar.png)

![Una carpeta con su propio fondo](../capturas/fondo.png)

### Todos los comandos y atajos

**Paleta de comandos** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): escribe lo que quieres hacer.

![Paleta de comandos](../capturas/paleta.png)

**Ajustes**: apariencia, botones de la ventana a la derecha o a la izquierda, iconos de archivo, vista predeterminada, búsqueda, móvil e integración con Windows.

![Ajustes](../capturas/ajustes.png)

**Todos los atajos de teclado se pueden cambiar**, y un mismo comando puede tener varios.

![Atajos de teclado](../capturas/atajos.png)

### Modo oscuro

![Modo oscuro](../capturas/oscuro.png)

### Y además

- **Deshacer y rehacer** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) para copiar, mover, renombrar, eliminar, carpetas nuevas y archivos comprimidos.
- **Cola de copia** con pausa, velocidad y gestión de conflictos.
- **Pestañas** que puedes fijar, renombrar y reordenar, y atrás y adelante con los botones laterales del ratón.
- **Red**: los equipos de tu red y sus carpetas compartidas, o conéctate a `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **El menú contextual completo de Windows** (7-Zip, Git, antivirus, "Enviar a"…) y arrastrar y soltar con cualquier otra app.
- **Integración con Windows** (opcional): "Abrir en Lince" en el menú contextual, <kbd>Win</kbd>+<kbd>E</kbd> y abrir todas las carpetas con Lince Explorer. Solo toca `HKEY_CURRENT_USER` y se deshace desde Ajustes.
- **Siempre listo**: al cerrar la ventana queda oculta usando muy poca memoria, así que se vuelve a abrir casi al instante.
- **Los lectores de pantalla** (Narrador, NVDA) pueden leer la interfaz.

## Qué tan rápido es

Medido en un PC (Ryzen, SSD NVMe, NVIDIA GT 1030, Windows 11), frente al propio motor de Windows.

| Tarea | Lince Explorer | Motor de Windows |
|---|--:|--:|
| Abrir una carpeta de 100.000 archivos, con la app en segundo plano | **112 ms** | |
| Abrir una carpeta de 100.000 archivos, en un arranque en frío | **179 ms** | |
| Copiar 10.000 archivos de 4 KB en 100 carpetas | **2,4 s** | 30 s |
| Enviar 20.000 archivos en 100 carpetas a la Papelera | **9–13 ms** | 3,2 s |
| Buscar por nombre en una unidad de 2,3 millones de entradas | **24 ms** | |
| Memoria con una carpeta de 100.000 archivos abierta | **33 MB** | |
| Memoria oculta en segundo plano | **5–18 MB** | |

<details>
<summary><b>Todas las mediciones y cómo se hicieron</b></summary>

#### Abrir una carpeta

Tiempo desde que se inicia la app hasta que la lista de la carpeta deja de cambiar: la ventana se captura con
`PrintWindow` cada 25 ms y "lista" es el último cambio antes de 500 ms sin cambios. Mediana de tres ejecuciones tras un calentamiento.
Ventana / lista / memoria (la cifra del Administrador de tareas). El índice de unidades no se carga en un arranque en frío.

| En un arranque en frío | Lince Explorer |
|---|---|
| Carpeta vacía | 124 ms / **151 ms** / **21 MB** |
| 1.000 archivos | 120 ms / **154 ms** / **26 MB** |
| 10.000 archivos | 123 ms / **162 ms** / **26 MB** |
| 100.000 archivos | 123 ms / **179 ms** / **33 MB** |

| App ya en marcha en segundo plano | Lince Explorer |
|---|---|
| Carpeta vacía | 90 ms / **103 ms** / **5 MB** |
| 1.000 archivos | 94 ms / **107 ms** / **7 MB** |
| 10.000 archivos | 90 ms / **105 ms** / **8 MB** |
| 100.000 archivos | 98 ms / **112 ms** / **18 MB** |

#### Copiar y eliminar

- 10.000 archivos de 4 KB en 100 carpetas, 8 rondas alternas, mediana: Lince Explorer 2,42 s, el motor de copia de Windows
  (el que usa el Explorador de archivos) 29–31 s. Los archivos pequeños se copian de 16 en 16 en SSD, de uno en uno en discos mecánicos y de 4 en 4 en unidades de red.
- 20.000 archivos en 100 carpetas a la Papelera: 9–13 ms, el motor de Windows 3,2 s. Los archivos se mueven a la carpeta
  `$Recycle.Bin` de la unidad con el mismo formato que usa Windows, así que la Papelera del escritorio los ve y los restaura.

#### Búsqueda

- Por nombre en toda la unidad D: (2,29 millones de entradas) con el índice: 24 ms. Dentro de una carpeta de C:: 8 ms.
- `fecha:hoy` en todo el PC, a partir del diario de cambios de NTFS de tres unidades: 4.494 resultados en 2 s.
- Crear el índice directamente desde la Master File Table de NTFS: 1,57 millones de entradas en un disco duro USB en 137 s.

#### Por qué es tan rápido

- Su propia ventana Direct3D 11: el primer fotograma lo dibuja WARP (el renderizador por CPU de Windows, ~10 ms) mientras la tarjeta gráfica arranca
  en otro hilo, y la tarjeta toma el relevo un segundo después sin que nada cambie en pantalla.
- Los iconos y tipos de archivo se guardan en caché en disco, así que el primer fotograma ya sale completo.
- Las carpetas se listan con `GetFileInformationByHandleEx` (100.000 archivos en ~28 ms), y ningún trabajo de disco se ejecuta nunca en el hilo de la ventana.
- En segundo plano, la carpeta que abres se lista mientras la ventana sigue oculta y se muestra ya dibujada.

</details>

## Teclado

<details>
<summary><b>Mostrar todos los atajos</b></summary>

Todos los atajos se pueden cambiar en Ajustes › Atajos.

| Teclas | Qué hacen |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> o <kbd>F1</kbd> | Paleta de comandos |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espacio</kbd> | Lince Mini, desde cualquier programa |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>F</kbd> | Buscar / búsqueda avanzada |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Ir a una carpeta |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Nueva pestaña / cerrar pestaña |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Iconos, lista, columnas, galería |
| <kbd>Espacio</kbd> | Vista rápida |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Doble panel / cambiar de lado |
| <kbd>Mayús</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>Y</kbd> | Comparar / sincronizar ambos lados |
| <kbd>Mayús</kbd>+<kbd>F5</kbd> / <kbd>Mayús</kbd>+<kbd>F6</kbd> | Copiar / mover al otro lado |
| <kbd>F2</kbd> | Renombrar (con varios seleccionados: renombrado masivo) |
| <kbd>Supr</kbd> / <kbd>Mayús</kbd>+<kbd>Supr</kbd> | Papelera / eliminar definitivamente |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Deshacer / rehacer |
| <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Mayús</kbd>+<kbd>U</kbd> | Tamaños de carpeta / mapa de uso del disco |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Mostrar elementos ocultos |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Ajustes |

</details>

## Instalación

**Instalador:** descarga [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (o
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) para Windows en ARM) y ejecútalo. Se instala solo para tu
usuario, así que no pide permisos de administrador (si quieres, puedes elegir "todos los usuarios"), añade Lince Explorer al menú
Inicio y te deja elegir la integración con Windows: "Abrir en Lince" en el menú contextual, Win+E y abrir las carpetas por defecto.
Se desinstala desde **Configuración → Aplicaciones**, como cualquier otra aplicación.

**Portable:** descarga el [zip portable](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), descomprímelo donde quieras y abre `lince.exe`.

Necesita Windows 10 u 11. Los ajustes se guardan en `%APPDATA%\Lince` y el índice de búsqueda y las cachés en `%LOCALAPPDATA%\Lince`.

Lince Explorer solo funciona en Windows: se basa en Direct3D 11, el shell de Windows, el diario y la Master File Table de NTFS, Media Foundation
y la Papelera de reciclaje.

<a id="build-from-source"></a>

### Compilar desde el código fuente

[Rust](https://rustup.rs) 1.100 o posterior y las herramientas de compilación de C++ de Visual Studio (la cadena de herramientas MSVC de Rust enlaza con ellas).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Para compilar el instalador, instala [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 o posterior y ejecuta
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (se genera en `dist\`).

Al subir una etiqueta como `v0.2.0`, [GitHub Actions](../../.github/workflows/release.yml) ejecuta las pruebas, compila x64 y ARM64 y adjunta
los instaladores y los zip portables a la versión.

<details>
<summary><b>Estructura del proyecto</b></summary>

| Carpeta | Qué contiene |
|---|---|
| `src/gfx` | La ventana: winit, egui-winit y un renderizador Direct3D 11 |
| `src/app` | Todo lo que ves: pestañas, vistas, vista previa, paleta, ajustes, doble panel, sincronización, duplicados |
| `src/search` | El índice de unidades, el diario de NTFS y la búsqueda recorriendo el disco |
| `src/archive` | ZIP, 7z, RAR, tar e ISO: listar, leer, extraer, editar |
| `src/win` | Todo lo que habla con Windows: listado, iconos, menú del shell, Papelera, vídeo, PDF, fuentes, 3D |
| `src/core` | Lógica pura con pruebas: orden natural, consultas, formatos, diferencias por líneas |
| `vendor/egui-winit` | egui-winit con un arreglo de una línea para que AltGr escriba texto |

Más detalles: [funciones](../../docs/FUNCIONES.md), [arquitectura](../../docs/ARQUITECTURA.md), [rendimiento](../../docs/RENDIMIENTO.md).

</details>

## Contribuir

Los informes de errores, las ideas y los pull requests son bienvenidos: consulta [CONTRIBUTING.md](../../CONTRIBUTING.md). Informa de los problemas de seguridad en privado
como se explica en [SECURITY.md](../../SECURITY.md).

## Agradecimientos

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  y el resto de crates de `Cargo.toml`.
- Los archivos RAR se leen con [rarchive](https://crates.io/crates/rarchive) (MIT), un lector de RAR escrito en Rust.
- Los iconos por tipo de archivo vienen de [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Licencia

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. El nombre, el logotipo y el icono de Lince Explorer están en `docs/marca/` y `assets/`.
