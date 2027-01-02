<p align="center">
  <b>English</b> ·
  <a href="docs/readme/README.es.md">Español</a> ·
  <a href="docs/readme/README.zh-CN.md">简体中文</a> ·
  <a href="docs/readme/README.zh-TW.md">繁體中文</a> ·
  <a href="docs/readme/README.ja.md">日本語</a> ·
  <a href="docs/readme/README.ko.md">한국어</a> ·
  <a href="docs/readme/README.de.md">Deutsch</a> ·
  <a href="docs/readme/README.fr.md">Français</a> ·
  <a href="docs/readme/README.it.md">Italiano</a> ·
  <a href="docs/readme/README.pt-BR.md">Português (Brasil)</a> ·
  <a href="docs/readme/README.ru.md">Русский</a> ·
  <a href="docs/readme/README.uk.md">Українська</a> ·
  <a href="docs/readme/README.pl.md">Polski</a> ·
  <a href="docs/readme/README.nl.md">Nederlands</a> ·
  <a href="docs/readme/README.tr.md">Türkçe</a> ·
  <a href="docs/readme/README.ar.md">العربية</a> ·
  <a href="docs/readme/README.fa.md">فارسی</a> ·
  <a href="docs/readme/README.hi.md">हिंदी</a> ·
  <a href="docs/readme/README.ml.md">മലയാളം</a> ·
  <a href="docs/readme/README.gu.md">ગુજરાતી</a> ·
  <a href="docs/readme/README.id.md">Bahasa Indonesia</a> ·
  <a href="docs/readme/README.vi.md">Tiếng Việt</a> ·
  <a href="docs/readme/README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: an open-source file explorer for Windows, written in Rust" src="docs/marca/banner.png" width="100%">

<p align="center">
  <b>A file explorer for Windows that never waits on the disk.</b><br>
  Instant search, tabs, dual pane, archives that open like folders and a preview on <kbd>Space</kbd>.<br>
  Looks like the macOS Finder. Written from scratch in Rust. Open source.
</p>

<p align="center"><sub>Developed by <b>CloudBird Technologies</b> · Created by <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.11 s</h3>to open a folder of 100,000 files<br><sub>0.18 s from a cold start</sub></td>
    <td align="center" width="25%"><h3>12×</h3>faster copying of 10,000 small files<br><sub>2.4 s, Windows' own engine: 30 s</sub></td>
    <td align="center" width="25%"><h3>0.01 s</h3>to send 20,000 files to the Recycle Bin<br><sub>Windows' own engine: 3.2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>to search 2.3 million files by name<br><sub>its own index of your drives</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Latest version" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 and 11, x64 and ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Download for Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Download for Windows on ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Build from source" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>An installer for Windows 10 and 11, no administrator rights needed. Prefer no install? Get the <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">portable zip</a>.</sub>
</p>

> [!NOTE]
> **The interface is in Spanish for now.** Translations of the app itself are planned; this page is available in 23 languages.
> Windows SmartScreen may say "Windows protected your PC" the first time, because the app isn't code-signed yet: click
> **More info**, then **Run anyway**.

## What's new in 0.1.13

- **Lince Mini**: press <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> in any app, find a file and drag it straight into Premiere, Blender or your code editor.
- **Actions that fit what you select**: images (convert, resize, compress, metadata, compare), archives (look inside, extract here, check) and code projects (terminal, editor, Git status and changes).
- **Folder identity**: give a folder its own colour, badge, icon and background.

The full list is in [CHANGELOG.md](CHANGELOG.md).

## Features

### Looks and feels like Windows 11

Tabs sit at the very top, the toolbar spans the window and the sidebar holds your favourites, drives (with a bar showing how full they are), network and colour tags. Light mode, dark mode or whatever Windows uses.

**Address bar.** Click the folder name (or press <kbd>Ctrl</kbd>+<kbd>L</kbd>) and type a path. Your recent folders drop down, and as you type it suggests the subfolders that match: <kbd>↑</kbd>/<kbd>↓</kbd> to pick, <kbd>Tab</kbd> to complete, <kbd>Enter</kbd> to go. It also takes `%VARIABLES%`, network paths and commands like `cmd` or `code .`.

![Address bar with recent folders and suggestions](docs/capturas/barra-direcciones.png)

**Command bar.** New folder or text document, cut, copy, paste, rename, share and delete, plus **Sort** and **View** menus. What you select adds its own actions, like Windows: *Set as desktop background* and *Rotate left/right* for pictures, *Extract all* for archives.

![Command bar with the Sort menu](docs/capturas/barra-comandos.png)

**Three styles, your way** (Settings › Appearance): **Windows 11** (WinUI 3 with Mica, the default), **Material 3** (tonal colours from your accent, pill-shaped selection) or **macOS** (the Finder look, with **Liquid Glass**). Pick light, dark or like Windows, any accent colour (or the one Windows uses), the transparency (none, Mica or Acrylic/Liquid Glass) and how much shows through, how round the corners are, the size of the whole interface and alternating rows. Every change shows instantly.

**Drag and drop.** Drag files onto any folder (in the list, the sidebar, the path bar, a tab or the other side of the split view) and it lights up: on the same drive they move, to another drive they are copied, like in Windows; hold <kbd>Ctrl</kbd> to copy or <kbd>Shift</kbd> to move. Drop them on *Recycle Bin* to delete, or drag them out of the window into any other app. **Rename** with a click on the name of the selected file, like in the Finder, or with <kbd>F2</kbd>.

### Four ways to see a folder

**List** with sortable, resizable columns and the details pane on the right.

![List view with the details pane](docs/capturas/principal.png)

**Icons** with real thumbnails: photos, videos, PDF, Office documents and 3D models. Every file keeps its usual icon or thumbnail, with a small badge in the corner that tells you its type at a glance (over 1,100 extensions, in the style of Material Icon Theme).

![Icons with thumbnails and file-type badges](docs/capturas/iconos.png)

**Icon sizes like Windows**: extra large, large, medium and small, from the View menu, or any size in between with <kbd>Ctrl</kbd> + mouse wheel or the slider in the status bar.

![Extra large icons and the View menu](docs/capturas/tamanos-iconos.png)

**Columns**, like the macOS Finder: each folder opens in the next column, and the last one previews the file.

![Columns view with a JSON preview](docs/capturas/columnas.png)

**Gallery**: a big preview on top and a strip of thumbnails below, to go through photos with <kbd>←</kbd> and <kbd>→</kbd>.

![Gallery view](docs/capturas/galeria.png)

### Preview almost anything, without opening another app

The details pane shows the file, and <kbd>Space</kbd> opens it big (Quick Look). No other program needs to be installed.

**3D models** (glTF/GLB, FBX, 3MF, STL and OBJ) turn as you move the mouse over them. 3MF files from Bambu Studio, PrusaSlicer or Cura show the picture they carry.

![A 3D model in the details pane](docs/capturas/modelo-3d.png)

**PDF** with every page, plus Word, Excel and PowerPoint.

![A PDF in the details pane](docs/capturas/pdf.png)

**Video and audio** play with sound; in the icons view, moving the mouse over a video scrubs through it, like on YouTube.

![A video in the details pane](docs/capturas/video.png)

**Code with syntax colours** (about 30 languages) and text, in the pane or with <kbd>Space</kbd>.

![Quick Look on a JavaScript file](docs/capturas/vista-rapida-codigo.png)

**Fonts** without installing them, with their name and author.

![A font preview](docs/capturas/fuente.png)

### Archives open like folders

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) and ISO open with a double click and you browse them like any folder, with thumbnails and previews inside. ZIP, 7z and tar can be changed inside: paste, rename, delete or add a folder. Archives with a password ask for it once.

![Inside a ZIP, with thumbnails](docs/capturas/zip.png)

RAR is read by a reader written in Rust; no WinRAR needed.

![Inside a RAR, with a code preview](docs/capturas/rar.png)

**Compress** to ZIP or 7z, with an optional AES-256 password.

![Compress three photos](docs/capturas/comprimir.png)

### Search

**Instant search** across whole drives: Lince keeps its own index of file names (like Everything) and updates it from the NTFS change journal. Search in this folder, in its subfolders or everywhere. Turn on **Fast index** in Settings › Search and it works like Everything all the time: indexes are rebuilt by reading the NTFS Master File Table (seconds instead of minutes) and kept up to date by following the change journal live, without watching whole drives. Windows asks for permission once, when you turn it on.

![Search results](docs/capturas/buscar.png)

**Advanced search** with the filter button in the search box (or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>): type, size, date, path, text inside files and regular expressions, as chips you click or as words you type (`tipo:imagen tamaño:>60kb`). Save a search and it stays in the sidebar.

![Advanced search with filters](docs/capturas/busqueda-avanzada.png)

### Tools

Everything is one click away in the **Tools** menu (the wrench), each with a line that says what it does.

![The Tools menu](docs/capturas/herramientas.png)

**Dual pane and compare.** Two folders side by side (<kbd>Ctrl</kbd>+<kbd>D</kbd>), to copy or move between them. *Compare* marks what is only on one side or different.

![Comparing two folders](docs/capturas/comparar.png)

**Sync** in one step: left to right, right to left, both ways, or a mirror. It shows what will be copied before doing it.

![Sync two folders](docs/capturas/sincronizar.png)

**Duplicate finder**: files with the same name, size and content, grouped by the space you would get back. Keep the oldest or the newest copy and send the rest to the Recycle Bin.

![Duplicates](docs/capturas/duplicados.png)

**Disk usage map**: rectangles as big as what they take, coloured by type, with a legend. Click a folder to go in.

![Disk usage map](docs/capturas/mapa.png)

**Folder sizes** on demand in the list (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![Folder sizes in the list](docs/capturas/tamanos-carpetas.png)

**Phone over Wi-Fi.** Scan the QR code with your phone and send photos and videos to the PC, or pick files on the PC to download them on the phone. Nothing goes through the internet and no app is needed on the phone.

![Receive files from the phone](docs/capturas/telefono.png)

**Colour tags** for any file or folder, listed in the sidebar to see all files with a tag.

![Colour tags](docs/capturas/etiquetas.png)

**Bulk rename** (<kbd>F2</kbd> with several files selected): find and replace, add before or after, number, with a preview of every new name.

![Bulk rename](docs/capturas/renombrar.png)

### Tidy up and protect

**Organize** (command bar, next to Sort and View): creates one folder per file type and moves the loose files into it, by extension (`pdf`, `html`, `jpg`…) or by kind (Images, Documents, Videos, Code, 3D models…). You see every folder before anything moves, files that are still downloading or open stay put, and <kbd>Ctrl</kbd>+<kbd>Z</kbd> puts everything back.

![Organize a folder by file type](docs/capturas/organizar.png)

**Shelf** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>, or drag files onto it): a tray for files from different folders. Then copy or move them all into the folder you are in, or drag them together into any app.

![The shelf with files from several folders](docs/capturas/estante.png)

**Automatic rules**: "whatever lands in Downloads, if it's a PDF, goes to Documents\PDF\\{year}". Each file is moved when it has finished downloading, while Lince is open or in the background; a rule can also copy instead of move, match part of the name, and be applied to what is already there. Every move can be undone.

![Automatic rules](docs/capturas/reglas.png)

**Encrypted vault** (New › Encrypted vault): a folder protected with a password that opens like any other, with previews, drag and drop and renaming inside. Closed, its contents and even its file names are encrypted (AES-256). It closes itself when Lince goes to the background, and files opened from it are wiped from the temporary folder. It is a standard 7z file, so 7-Zip can open it with the password too.

![Inside an open vault](docs/capturas/boveda.png)

**Previous versions** of a file (right click › Previous versions): the copies Windows already keeps, from File History and volume snapshots. Open one, save it next to the file, or restore it (the current one goes to the Recycle Bin). If Windows isn't keeping copies, it explains how to turn File History on.

![Previous versions of a file](docs/capturas/versiones.png)

### Lince Mini

Press <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> while you are editing a video, modelling in Blender or writing code: a small Lince window appears next to the mouse, on top of everything. Type to find a file (or browse from the shelf, your recent folders and places) and drag it straight into the app you were using. No switching windows, no full explorer, no lost focus. <kbd>Ctrl</kbd>+click picks several to drag together, <kbd>Enter</kbd> opens, <kbd>Ctrl</kbd>+<kbd>Enter</kbd> shows the file in the full Lince, and <kbd>Esc</kbd> or clicking anywhere else puts everything back as it was.

![Lince Mini](docs/capturas/mini.png)

### Actions that fit what you select

Right click (or the button that appears in the command bar) puts what makes sense for the selection at the top, without submenus and without options that don't apply:

- **Images**: convert to PNG, JPG, WebP, BMP, TIFF or GIF; resize by percentage or to a maximum size; compress as JPG; edit title, authors, tags, comments and rating; remove camera, GPS and other metadata without recompressing; compare two side by side. A new file is always created next to the original, and <kbd>Ctrl</kbd>+<kbd>Z</kbd> removes it.
- **Archives**: look inside, extract here (no extra folder), extract to a folder, and check that nothing is damaged.
- **Code projects** (Rust, Node.js, Python, .NET, Go, Unity… or any Git repository): open a terminal, open the folder in VS Code, Cursor, VSCodium or Zed, see the Git status (branch, changed files, last commit) and the changes, coloured.

![Image actions in the command bar](docs/capturas/acciones-imagen.png)

![Resize three photos at once](docs/capturas/redimensionar.png)

![Archive actions](docs/capturas/acciones-zip.png)

![Git changes of a project](docs/capturas/git.png)

### Your folders, your way

**Customize folder** (right click on a folder): a colour, a badge (pictures, music, code, Git, Blender, a lock…), your own image as the icon, and a colour or picture as the background when you open it. Lince keeps this itself, so it works on any drive, doesn't touch the folder or its `desktop.ini`, and follows the folder when you rename it.

![Folders with their own colours and badges](docs/capturas/identidad.png)

![Customize folder](docs/capturas/personalizar.png)

![A folder with its own background](docs/capturas/fondo.png)

### Every command and shortcut

**Command palette** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): type what you want to do.

![Command palette](docs/capturas/paleta.png)

**Settings**: appearance, window buttons on the right or the left, file icons, default view, search, phone and Windows integration.

![Settings](docs/capturas/ajustes.png)

**Every keyboard shortcut can be changed**, and one command can have several.

![Keyboard shortcuts](docs/capturas/atajos.png)

### Dark mode

![Dark mode](docs/capturas/oscuro.png)

### And also

- **Undo and redo** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) for copy, move, rename, delete, new folders and archives.
- **Copy queue** with pause, speed and conflict handling.
- **Tabs** you can pin, rename and reorder, and back and forward with the mouse's side buttons.
- **Network**: computers on your network and shared folders, or connect to `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **The full Windows context menu** (7-Zip, Git, antivirus, "Send to"…) and drag and drop with every other app.
- **Windows integration** (optional): "Open in Lince" in the context menu, <kbd>Win</kbd>+<kbd>E</kbd>, and opening every folder with Lince Explorer. It only touches `HKEY_CURRENT_USER` and is undone from Settings.
- **Always ready**: closing the window keeps it hidden with very little memory, so it opens again almost instantly.
- **Screen readers** (Narrator, NVDA) can read the interface.

## How fast

Measured on one PC (Ryzen, NVMe SSD, NVIDIA GT 1030, Windows 11), against Windows' own engine.

| Task | Lince Explorer | Windows' own engine |
|---|--:|--:|
| Open a folder of 100,000 files, app in the background | **112 ms** | |
| Open a folder of 100,000 files, from a cold start | **179 ms** | |
| Copy 10,000 files of 4 KB in 100 folders | **2.4 s** | 30 s |
| Send 20,000 files in 100 folders to the Recycle Bin | **9–13 ms** | 3.2 s |
| Search a drive of 2.3 million entries by name | **24 ms** | |
| Memory with a 100,000-file folder open | **33 MB** | |
| Memory hidden in the background | **5–18 MB** | |

<details>
<summary><b>Every measurement, and how it was taken</b></summary>

#### Opening a folder

Time from starting the app until the folder's list stands still: the window is captured with
`PrintWindow` every 25 ms and "ready" is the last change before 500 ms without changes. Median of three runs after a warm-up.
Window / ready / memory (Task Manager's figure). The drive index is not loaded during a cold start.

| From a cold start | Lince Explorer |
|---|---|
| Empty folder | 124 ms / **151 ms** / **21 MB** |
| 1,000 files | 120 ms / **154 ms** / **26 MB** |
| 10,000 files | 123 ms / **162 ms** / **26 MB** |
| 100,000 files | 123 ms / **179 ms** / **33 MB** |

| App already running in the background | Lince Explorer |
|---|---|
| Empty folder | 90 ms / **103 ms** / **5 MB** |
| 1,000 files | 94 ms / **107 ms** / **7 MB** |
| 10,000 files | 90 ms / **105 ms** / **8 MB** |
| 100,000 files | 98 ms / **112 ms** / **18 MB** |

#### Copying and deleting

- 10,000 files of 4 KB in 100 folders, 8 alternating rounds, median: Lince Explorer 2.42 s, Windows' copy engine
  (the one File Explorer uses) 29–31 s. Small files are copied 16 at a time on SSDs, 1 at a time on spinning disks and 4 at a time on network drives.
- 20,000 files in 100 folders to the Recycle Bin: 9–13 ms, Windows' engine 3.2 s. Files are moved into the drive's
  `$Recycle.Bin` in the same format Windows uses, so the desktop Recycle Bin sees and restores them.

#### Search

- By name over all of drive D: (2.29 million entries) with the index: 24 ms. Under one folder of C:: 8 ms.
- `fecha:hoy` (today) over the whole PC, from the NTFS change journal of three drives: 4,494 results in 2 s.
- Building the index straight from the NTFS Master File Table: 1.57 million entries on a USB hard disk in 137 s.

#### How it is so fast

- Its own Direct3D 11 window: the first frame is drawn by WARP (Windows' CPU renderer, ~10 ms) while the graphics card starts
  in another thread, and the card takes over a second later without anything changing on screen.
- Icons and file types are cached on disk, so the first frame is already complete.
- Folders are listed with `GetFileInformationByHandleEx` (100,000 files in ~28 ms), and no disk work ever runs on the window's thread.
- In the background, a folder you open is listed while the window is still hidden and shown already drawn.

</details>

## Keyboard

<details>
<summary><b>Show all shortcuts</b></summary>

Every shortcut can be changed in Settings › Shortcuts.

| Keys | What they do |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> or <kbd>F1</kbd> | Command palette |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Lince Mini, from any app |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Search / advanced search |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Go to a folder |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | New tab / close tab |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Icons, list, columns, gallery |
| <kbd>Space</kbd> | Quick Look |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Dual pane / switch side |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Compare / sync both sides |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Copy / move to the other side |
| <kbd>F2</kbd> | Rename (several selected: bulk rename) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | Recycle Bin / delete permanently |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Undo / redo |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Folder sizes / disk usage map |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Show hidden items |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Settings |

</details>

## Install

**Installer:** download [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (or
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) for Windows on ARM) and run it. It installs for your
user only, so it doesn't ask for administrator rights (you can choose "all users" instead), adds Lince Explorer to the Start
menu and lets you pick the Windows integration: "Open in Lince" in the right-click menu, Win+E and opening folders by default.
Remove it from **Settings → Apps** like any other app.

**Portable:** download the [portable zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), unzip it anywhere and open `lince.exe`.

It needs Windows 10 or 11. Settings live in `%APPDATA%\Lince` and the search index and caches in `%LOCALAPPDATA%\Lince`.

Lince Explorer is Windows only: it is built on Direct3D 11, the Windows shell, the NTFS journal and Master File Table, Media Foundation
and the Recycle Bin.

<a id="build-from-source"></a>

### Build from source

You need [Rust](https://rustup.rs) 1.100 or newer and the Visual Studio C++ build tools (Rust's MSVC toolchain links with them).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

To build the installer, install [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 or newer and run
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (it goes to `dist\`).

Pushing a tag such as `v0.2.0` makes [GitHub Actions](.github/workflows/release.yml) run the tests, build x64 and ARM64 and attach
the installers and portable zips to the release.

<details>
<summary><b>Project layout</b></summary>

| Folder | What's in it |
|---|---|
| `src/gfx` | The window: winit, egui-winit and a Direct3D 11 renderer |
| `src/app` | Everything you see: tabs, views, preview, palette, settings, dual pane, sync, duplicates |
| `src/search` | The drive index, the NTFS journal and searching by walking the disk |
| `src/archive` | ZIP, 7z, RAR, tar and ISO: listing, reading, extracting, editing |
| `src/win` | Everything that talks to Windows: listing, icons, shell menu, Recycle Bin, video, PDF, fonts, 3D |
| `src/core` | Pure logic with tests: natural sort, queries, formats, line diffs |
| `vendor/egui-winit` | egui-winit with a one-line fix so AltGr types text |

More detail (in Spanish): [features](docs/FUNCIONES.md), [architecture](docs/ARQUITECTURA.md), [performance](docs/RENDIMIENTO.md).

</details>

## Contributing

Bug reports, ideas and pull requests are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). Please report security issues privately
as described in [SECURITY.md](SECURITY.md).

## Thanks

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  and the rest of the crates in `Cargo.toml`.
- RAR archives are read with [rarchive](https://crates.io/crates/rarchive) (MIT), a RAR reader written in Rust.
- File-type icons come from [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

Only files built from this repository by its [GitHub Actions release workflow](.github/workflows/release.yml) are signed: `lince.exe`
and the installers. Every release is approved by hand before it is signed.

- Committers and reviewers: [DemiLexor](https://github.com/DemiLexor). Pull requests from other contributors are reviewed before they
  are merged.
- Approvers: [DemiLexor](https://github.com/DemiLexor).

Privacy: Lince Explorer has no telemetry. This program will not transfer any information to other networked systems unless
specifically requested by the user or the person installing or operating it. See the [privacy policy](PRIVACY.md).

## License

[MIT](LICENSE) © DemiLexor · CloudBird Technologies. The Lince Explorer name, logo and icon are in `docs/marca/` and `assets/`.
