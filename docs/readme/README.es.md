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

## Novedades de la 0.1.0

La primera versión pública:

- **Búsqueda instantánea** en unidades enteras con su propio índice de nombres, siempre al día gracias al diario de cambios de NTFS, además de filtros (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, expresiones regulares con `re:`) y búsquedas guardadas.
- **Cuatro vistas**: iconos con miniaturas, lista, columnas y galería, con pestañas, barra lateral, etiquetas de color y modo claro u oscuro.
- **Vista previa** en el panel lateral y vista rápida con <kbd>Espacio</kbd>: imágenes, vídeo y audio con sonido, PDF, Word, Excel y PowerPoint, **código con colores de sintaxis**, **fuentes** sin instalarlas y **modelos 3D** (STL y OBJ) que giran al mover el ratón.
- **Archivos comprimidos como carpetas**: ZIP, 7z, RAR, tar e ISO. ZIP, 7z y tar se pueden editar por dentro; crea ZIP o 7z con contraseña AES-256.
- **Doble panel** para comparar dos carpetas y **sincronizarlas en un paso** (en un sentido, en el otro, en ambos o en espejo).
- **Cola de copia** con pausa, velocidad y conflictos, y **deshacer** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) para casi todo.
- **Buscador de duplicados**, **mapa de uso del disco** y **envío de archivos desde y hacia el móvil** por la red local con un código QR.
- **Todos los atajos de teclado se pueden cambiar**, y los lectores de pantalla (Narrador, NVDA) pueden leer la interfaz.

La lista completa está en [CHANGELOG.md](../../CHANGELOG.md).

## Capturas

| | |
|---|---|
| ![Lista con vista previa](../../docs/capturas/principal.png) **Lista** con el panel de vista previa | ![Iconos con miniaturas](../../docs/capturas/iconos.png) **Iconos** con miniaturas |
| ![Galería](../../docs/capturas/galeria.png) **Galería**: una vista previa grande y una tira de miniaturas | ![Columnas](../../docs/capturas/columnas.png) **Columnas**, como en el Finder |
| ![Modo oscuro con código](../../docs/capturas/oscuro-codigo.png) **Modo oscuro** y código con colores | ![Vista rápida](../../docs/capturas/vista-rapida-codigo.png) **Vista rápida** con <kbd>Espacio</kbd> |
| ![Modelo 3D](../../docs/capturas/modelo-3d.png) **Modelos 3D** que giran con el ratón | ![Vídeo](../../docs/capturas/video.png) **Vídeo** que se recorre moviendo el ratón |
| ![Comparar](../../docs/capturas/comparar.png) **Doble panel** comparando dos carpetas | ![Sincronizar](../../docs/capturas/sincronizar.png) **Sincronización** en un paso |
| ![Duplicados](../../docs/capturas/duplicados.png) **Duplicados** por nombre, tamaño y contenido | ![Mapa del disco](../../docs/capturas/mapa.png) **Mapa de uso del disco** |
| ![Paleta de comandos](../../docs/capturas/paleta.png) **Paleta de comandos** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Atajos](../../docs/capturas/atajos.png) **Atajos configurables** |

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

## Qué hace

- **Navegación.** Pestañas que puedes fijar, renombrar y reordenar, atrás y adelante con los botones laterales del ratón, doble panel, iconos, lista, columnas
  y galería, panel de vista previa, etiquetas de color, "Este equipo", la Papelera y las carpetas compartidas de red.
- **Búsqueda.** Un índice de nombres de tus unidades (como Everything), siempre al día gracias al diario de NTFS, con filtros por tipo, tamaño,
  fecha, ruta, contenido y expresiones regulares, y búsquedas guardadas en la barra lateral.
- **Archivos.** Deshacer y rehacer, renombrado masivo con vista previa, tamaños de carpeta bajo demanda, el menú contextual completo de Windows, arrastrar y soltar con
  cualquier otra app y una cola de copia con pausa y gestión de conflictos.
- **Archivos comprimidos.** ZIP, 7z, RAR, tar e ISO se abren como carpetas; ZIP, 7z y tar se pueden editar por dentro.
- **Herramientas.** Comparar y sincronizar dos carpetas, buscar duplicados, un mapa de uso del disco y enviar archivos desde y hacia el móvil por wifi.
- **Windows.** Opcionalmente, "Abrir en Lince" en el menú contextual, <kbd>Win</kbd>+<kbd>E</kbd> y abrir todas las carpetas con Lince
  Explorer. Solo toca `HKEY_CURRENT_USER` y se deshace desde Ajustes.
- **Segundo plano.** Al cerrar la ventana queda oculta usando muy poca memoria, así que se vuelve a abrir casi al instante.

<details>
<summary><b>Teclado</b></summary>

Todos los atajos se pueden cambiar en Ajustes › Atajos.

| Teclas | Qué hacen |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> o <kbd>F1</kbd> | Paleta de comandos (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espacio</kbd> desde cualquier app) |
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
