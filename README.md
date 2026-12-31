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

## What's new in 0.1.0

The first public release:

- **Instant search** across whole drives with its own name index, kept up to date with the NTFS change journal, plus filters (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, `re:` regular expressions) and saved searches.
- **Four views**: icons with thumbnails, list, columns and gallery, with tabs, a sidebar, colour tags and light or dark mode.
- **Preview** in the side panel and Quick Look on <kbd>Space</kbd>: pictures, video and audio with sound, PDF, Word, Excel and PowerPoint, **code with syntax colours**, **fonts** without installing them and **3D models** (STL and OBJ) that turn as you move the mouse.
- **Archives as folders**: ZIP, 7z, RAR, tar and ISO. ZIP, 7z and tar can be edited inside; create ZIP or 7z with AES-256 passwords.
- **Dual pane** to compare two folders and **sync them in one step** (one way, the other way, both ways or mirror).
- **Copy queue** with pause, speed and conflicts, and **undo** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) for almost everything.
- **Duplicate finder**, **disk usage map** and **send files to and from your phone** over the local network with a QR code.
- **Every keyboard shortcut can be changed**, and screen readers (Narrator, NVDA) can read the interface.

The full list is in [CHANGELOG.md](CHANGELOG.md).

## Screenshots

| | |
|---|---|
| ![List with preview](docs/capturas/principal.png) **List** with the preview pane | ![Icons with thumbnails](docs/capturas/iconos.png) **Icons** with thumbnails |
| ![Gallery](docs/capturas/galeria.png) **Gallery**: a big preview and a strip of thumbnails | ![Columns](docs/capturas/columnas.png) **Columns**, like the Finder |
| ![Dark mode with code](docs/capturas/oscuro-codigo.png) **Dark mode** and code with colours | ![Quick Look](docs/capturas/vista-rapida-codigo.png) **Quick Look** on <kbd>Space</kbd> |
| ![3D model](docs/capturas/modelo-3d.png) **3D models** that turn with the mouse | ![Video](docs/capturas/video.png) **Video** you scrub by moving the mouse |
| ![Compare](docs/capturas/comparar.png) **Dual pane** comparing two folders | ![Sync](docs/capturas/sincronizar.png) **Sync** in one step |
| ![Duplicates](docs/capturas/duplicados.png) **Duplicates** by name, size and content | ![Disk map](docs/capturas/mapa.png) **Disk usage map** |
| ![Command palette](docs/capturas/paleta.png) **Command palette** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Shortcuts](docs/capturas/atajos.png) **Configurable shortcuts** |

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

## What it does

- **Browsing.** Tabs you can pin, rename and reorder, back and forward with the mouse's side buttons, dual pane, icons, list, columns
  and gallery, a preview pane, colour tags, "This PC", the Recycle Bin and network shares.
- **Search.** A name index of your drives (like Everything), kept up to date with the NTFS journal, with filters for type, size,
  date, path, content and regular expressions, and saved searches in the sidebar.
- **Files.** Undo and redo, bulk rename with a preview, folder sizes on demand, the full Windows context menu, drag and drop with
  every other app, and a copy queue with pause and conflict handling.
- **Archives.** ZIP, 7z, RAR, tar and ISO open like folders; ZIP, 7z and tar can be edited inside.
- **Tools.** Compare and sync two folders, find duplicates, a disk usage map, and send files to and from your phone over Wi-Fi.
- **Windows.** Optionally "Open in Lince" in the context menu, <kbd>Win</kbd>+<kbd>E</kbd>, and opening every folder with Lince
  Explorer. It only touches `HKEY_CURRENT_USER` and is undone from Settings.
- **Background.** Closing the window keeps it hidden with very little memory, so it opens again almost instantly.

<details>
<summary><b>Keyboard</b></summary>

Every shortcut can be changed in Settings › Shortcuts.

| Keys | What they do |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> or <kbd>F1</kbd> | Command palette (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> from any app) |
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
