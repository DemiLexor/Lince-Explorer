<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <b>Deutsch</b> ·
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

<img alt="Lince Explorer: ein quelloffener Dateiexplorer für Windows, geschrieben in Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Ein Dateiexplorer für Windows, der nie auf die Festplatte wartet.</b><br>
  Sofortige Suche, Tabs, Zwei-Fenster-Ansicht, Archive, die sich wie Ordner öffnen, und eine Vorschau per <kbd>Leertaste</kbd>.<br>
  Sieht aus wie der Finder von macOS. Von Grund auf in Rust geschrieben. Open Source.
</p>

<p align="center"><sub>Entwickelt von <b>CloudBird Technologies</b> · Erstellt von <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>zum Öffnen eines Ordners mit 100.000 Dateien<br><sub>0,18 s nach einem Kaltstart</sub></td>
    <td align="center" width="25%"><h3>12×</h3>schneller beim Kopieren von 10.000 kleinen Dateien<br><sub>2,4 s; die Windows-eigene Engine: 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>um 20.000 Dateien in den Papierkorb zu verschieben<br><sub>die Windows-eigene Engine: 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>um 2,3 Millionen Dateien nach Namen zu durchsuchen<br><sub>mit einem eigenen Index deiner Laufwerke</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Neueste Version" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 und 11, x64 und ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Geschrieben in Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT-Lizenz" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Für Windows herunterladen (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Für Windows on ARM herunterladen (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Aus dem Quellcode bauen" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Ein Installationsprogramm für Windows 10 und 11, ganz ohne Administratorrechte. Lieber ohne Installation? Dann nimm das <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">portable Zip</a>.</sub>
</p>

> [!NOTE]
> **Die Oberfläche ist vorerst auf Spanisch.** Übersetzungen der App selbst sind geplant; diese Seite gibt es in 23 Sprachen.
> Beim ersten Start meldet Windows SmartScreen eventuell „Der Computer wurde durch Windows geschützt“, weil die App noch nicht signiert ist: Klicke auf
> **Weitere Informationen** und dann auf **Trotzdem ausführen**.

## Neu in 0.1.0

Die erste öffentliche Version:

- **Sofortige Suche** über ganze Laufwerke mit eigenem Namensindex, der über das NTFS-Änderungsjournal aktuell gehalten wird, dazu Filter (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, reguläre Ausdrücke mit `re:`) und gespeicherte Suchen.
- **Vier Ansichten**: Symbole mit Miniaturen, Liste, Spalten und Galerie, mit Tabs, Seitenleiste, Farbmarkierungen und hellem oder dunklem Modus.
- **Vorschau** im Seitenbereich und Quick Look per <kbd>Leertaste</kbd>: Bilder, Video und Audio mit Ton, PDF, Word, Excel und PowerPoint, **Code mit Syntaxfarben**, **Schriftarten** ohne Installation und **3D-Modelle** (STL und OBJ), die sich mit der Maus drehen.
- **Archive als Ordner**: ZIP, 7z, RAR, tar und ISO. ZIP, 7z und tar lassen sich direkt bearbeiten; ZIP oder 7z mit AES-256-Passwort erstellen.
- **Zwei-Fenster-Ansicht**, um zwei Ordner zu vergleichen und **in einem Schritt zu synchronisieren** (in eine Richtung, in die andere, in beide oder als Spiegelung).
- **Kopierwarteschlange** mit Pause, Geschwindigkeit und Konfliktbehandlung, und **Rückgängig** (<kbd>Strg</kbd>+<kbd>Z</kbd>) für fast alles.
- **Duplikatsuche**, **Speicherbelegungskarte** und **Dateien vom und zum Handy senden** über das lokale Netzwerk per QR-Code.
- **Jedes Tastenkürzel lässt sich ändern**, und Screenreader (Sprachausgabe, NVDA) können die Oberfläche vorlesen.

Die vollständige Liste steht in [CHANGELOG.md](../../CHANGELOG.md).

## Screenshots

| | |
|---|---|
| ![Liste mit Vorschau](../../docs/capturas/principal.png) **Liste** mit Vorschaubereich | ![Symbole mit Miniaturen](../../docs/capturas/iconos.png) **Symbole** mit Miniaturen |
| ![Galerie](../../docs/capturas/galeria.png) **Galerie**: eine große Vorschau und eine Miniaturleiste | ![Spalten](../../docs/capturas/columnas.png) **Spalten**, wie im Finder |
| ![Dunkler Modus mit Code](../../docs/capturas/oscuro-codigo.png) **Dunkler Modus** und farbiger Code | ![Quick Look](../../docs/capturas/vista-rapida-codigo.png) **Quick Look** per <kbd>Leertaste</kbd> |
| ![3D-Modell](../../docs/capturas/modelo-3d.png) **3D-Modelle**, die sich mit der Maus drehen | ![Video](../../docs/capturas/video.png) **Video**, das man per Mausbewegung durchspult |
| ![Vergleichen](../../docs/capturas/comparar.png) **Zwei-Fenster-Ansicht** beim Vergleich zweier Ordner | ![Synchronisieren](../../docs/capturas/sincronizar.png) **Synchronisieren** in einem Schritt |
| ![Duplikate](../../docs/capturas/duplicados.png) **Duplikate** nach Name, Größe und Inhalt | ![Speicherkarte](../../docs/capturas/mapa.png) **Speicherbelegungskarte** |
| ![Befehlspalette](../../docs/capturas/paleta.png) **Befehlspalette** (<kbd>Strg</kbd>+<kbd>P</kbd>) | ![Tastenkürzel](../../docs/capturas/atajos.png) **Anpassbare Tastenkürzel** |

## Wie schnell

Gemessen auf einem PC (Ryzen, NVMe-SSD, NVIDIA GT 1030, Windows 11), im Vergleich zur Windows-eigenen Engine.

| Aufgabe | Lince Explorer | Windows-eigene Engine |
|---|--:|--:|
| Ordner mit 100.000 Dateien öffnen, App im Hintergrund | **112 ms** | |
| Ordner mit 100.000 Dateien öffnen, nach Kaltstart | **179 ms** | |
| 10.000 Dateien à 4 KB in 100 Ordnern kopieren | **2,4 s** | 30 s |
| 20.000 Dateien in 100 Ordnern in den Papierkorb verschieben | **9–13 ms** | 3,2 s |
| Laufwerk mit 2,3 Millionen Einträgen nach Namen durchsuchen | **24 ms** | |
| Arbeitsspeicher mit geöffnetem Ordner mit 100.000 Dateien | **33 MB** | |
| Arbeitsspeicher versteckt im Hintergrund | **5–18 MB** | |

<details>
<summary><b>Alle Messungen und wie sie entstanden sind</b></summary>

#### Einen Ordner öffnen

Zeit vom Start der App, bis die Liste des Ordners stillsteht: Das Fenster wird alle 25 ms mit
`PrintWindow` aufgenommen, und „fertig“ ist die letzte Änderung vor 500 ms ohne Änderungen. Median aus drei Durchläufen nach einem Aufwärmlauf.
Fenster / fertig / Arbeitsspeicher (Wert aus dem Task-Manager). Der Laufwerksindex wird bei einem Kaltstart nicht geladen.

| Nach einem Kaltstart | Lince Explorer |
|---|---|
| Leerer Ordner | 124 ms / **151 ms** / **21 MB** |
| 1.000 Dateien | 120 ms / **154 ms** / **26 MB** |
| 10.000 Dateien | 123 ms / **162 ms** / **26 MB** |
| 100.000 Dateien | 123 ms / **179 ms** / **33 MB** |

| App läuft bereits im Hintergrund | Lince Explorer |
|---|---|
| Leerer Ordner | 90 ms / **103 ms** / **5 MB** |
| 1.000 Dateien | 94 ms / **107 ms** / **7 MB** |
| 10.000 Dateien | 90 ms / **105 ms** / **8 MB** |
| 100.000 Dateien | 98 ms / **112 ms** / **18 MB** |

#### Kopieren und Löschen

- 10.000 Dateien à 4 KB in 100 Ordnern, 8 abwechselnde Durchgänge, Median: Lince Explorer 2,42 s, Windows-Kopier-Engine
  (die der Datei-Explorer nutzt) 29–31 s. Kleine Dateien werden auf SSDs zu 16 gleichzeitig kopiert, auf Festplatten einzeln und auf Netzlaufwerken zu 4 gleichzeitig.
- 20.000 Dateien in 100 Ordnern in den Papierkorb: 9–13 ms, Windows-Engine 3,2 s. Die Dateien werden im selben Format wie bei Windows
  in den `$Recycle.Bin` des Laufwerks verschoben, sodass der Papierkorb auf dem Desktop sie sieht und wiederherstellt.

#### Suche

- Nach Namen über das gesamte Laufwerk D: (2,29 Millionen Einträge) mit dem Index: 24 ms. Innerhalb eines Ordners auf C:: 8 ms.
- `fecha:hoy` (heute) über den ganzen PC, aus dem NTFS-Änderungsjournal von drei Laufwerken: 4.494 Ergebnisse in 2 s.
- Aufbau des Index direkt aus der NTFS Master File Table: 1,57 Millionen Einträge auf einer USB-Festplatte in 137 s.

#### Warum es so schnell ist

- Ein eigenes Direct3D-11-Fenster: Das erste Bild zeichnet WARP (der CPU-Renderer von Windows, ~10 ms), während die Grafikkarte
  in einem anderen Thread startet; eine Sekunde später übernimmt die Karte, ohne dass sich auf dem Bildschirm etwas ändert.
- Symbole und Dateitypen werden auf der Festplatte zwischengespeichert, daher ist schon das erste Bild vollständig.
- Ordner werden mit `GetFileInformationByHandleEx` aufgelistet (100.000 Dateien in ~28 ms), und keine Festplattenarbeit läuft je im Fenster-Thread.
- Im Hintergrund wird ein geöffneter Ordner aufgelistet, während das Fenster noch versteckt ist, und erscheint bereits fertig gezeichnet.

</details>

## Was es kann

- **Navigation.** Tabs, die sich anheften, umbenennen und umsortieren lassen, Zurück und Vorwärts mit den Seitentasten der Maus, Zwei-Fenster-Ansicht, Symbole, Liste, Spalten
  und Galerie, ein Vorschaubereich, Farbmarkierungen, „Dieser PC“, der Papierkorb und Netzwerkfreigaben.
- **Suche.** Ein Namensindex deiner Laufwerke (wie Everything), über das NTFS-Journal aktuell gehalten, mit Filtern nach Typ, Größe,
  Datum, Pfad, Inhalt und regulären Ausdrücken sowie gespeicherten Suchen in der Seitenleiste.
- **Dateien.** Rückgängig und Wiederholen, Massenumbenennung mit Vorschau, Ordnergrößen auf Wunsch, das vollständige Windows-Kontextmenü, Drag & Drop mit
  jeder anderen App und eine Kopierwarteschlange mit Pause und Konfliktbehandlung.
- **Archive.** ZIP, 7z, RAR, tar und ISO öffnen sich wie Ordner; ZIP, 7z und tar lassen sich direkt bearbeiten.
- **Werkzeuge.** Zwei Ordner vergleichen und synchronisieren, Duplikate finden, eine Speicherbelegungskarte und Dateien per WLAN vom und zum Handy senden.
- **Windows.** Optional „In Lince öffnen“ im Kontextmenü, <kbd>Win</kbd>+<kbd>E</kbd> und das Öffnen aller Ordner mit Lince
  Explorer. Es ändert nur `HKEY_CURRENT_USER` und lässt sich in den Einstellungen rückgängig machen.
- **Hintergrund.** Beim Schließen bleibt das Fenster mit sehr wenig Arbeitsspeicher versteckt und öffnet sich daher fast sofort wieder.

<details>
<summary><b>Tastatur</b></summary>

Jedes Tastenkürzel lässt sich unter Einstellungen › Tastenkürzel ändern.

| Tasten | Funktion |
|---|---|
| <kbd>Strg</kbd>+<kbd>P</kbd> oder <kbd>F1</kbd> | Befehlspalette (<kbd>Strg</kbd>+<kbd>Alt</kbd>+<kbd>Leertaste</kbd> aus jeder App) |
| <kbd>Strg</kbd>+<kbd>F</kbd> / <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>F</kbd> | Suche / erweiterte Suche |
| <kbd>Strg</kbd>+<kbd>L</kbd> | Zu einem Ordner wechseln |
| <kbd>Strg</kbd>+<kbd>T</kbd> / <kbd>Strg</kbd>+<kbd>W</kbd> | Neuer Tab / Tab schließen |
| <kbd>Strg</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Symbole, Liste, Spalten, Galerie |
| <kbd>Leertaste</kbd> | Quick Look |
| <kbd>Strg</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Zwei-Fenster-Ansicht / Seite wechseln |
| <kbd>Umschalt</kbd>+<kbd>F2</kbd> / <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>Y</kbd> | Beide Seiten vergleichen / synchronisieren |
| <kbd>Umschalt</kbd>+<kbd>F5</kbd> / <kbd>Umschalt</kbd>+<kbd>F6</kbd> | Auf die andere Seite kopieren / verschieben |
| <kbd>F2</kbd> | Umbenennen (bei mehreren ausgewählten: Massenumbenennung) |
| <kbd>Entf</kbd> / <kbd>Umschalt</kbd>+<kbd>Entf</kbd> | Papierkorb / endgültig löschen |
| <kbd>Strg</kbd>+<kbd>Z</kbd> / <kbd>Strg</kbd>+<kbd>Y</kbd> | Rückgängig / Wiederholen |
| <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>S</kbd> / <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>U</kbd> | Ordnergrößen / Speicherbelegungskarte |
| <kbd>Strg</kbd>+<kbd>H</kbd> | Versteckte Elemente anzeigen |
| <kbd>Strg</kbd>+<kbd>,</kbd> | Einstellungen |

</details>

## Installation

**Installationsprogramm:** Lade [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (oder
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) für Windows on ARM) herunter und starte es. Es installiert nur für dein
Benutzerkonto und fragt deshalb nicht nach Administratorrechten (du kannst stattdessen „alle Benutzer“ wählen), fügt Lince Explorer dem Startmenü
hinzu und lässt dich die Windows-Integration auswählen: „Open in Lince“ im Kontextmenü, Win+E und das standardmäßige Öffnen von Ordnern.
Deinstallieren lässt es sich wie jede andere App über **Einstellungen → Apps**.

**Portabel:** Lade das [portable Zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)) herunter, entpacke es an einen beliebigen Ort und öffne `lince.exe`.

Benötigt wird Windows 10 oder 11. Die Einstellungen liegen in `%APPDATA%\Lince`, Suchindex und Caches in `%LOCALAPPDATA%\Lince`.

Lince Explorer gibt es nur für Windows: Es baut auf Direct3D 11, der Windows-Shell, dem NTFS-Journal und der Master File Table, Media Foundation
und dem Papierkorb auf.

<a id="build-from-source"></a>

### Aus dem Quellcode bauen

Du brauchst [Rust](https://rustup.rs) 1.100 oder neuer und die C++-Buildtools von Visual Studio (die MSVC-Toolchain von Rust linkt damit).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Um das Installationsprogramm zu bauen, installiere [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 oder neuer und führe
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` aus (das Ergebnis landet in `dist\`).

Wird ein Tag wie `v0.2.0` gepusht, führt [GitHub Actions](../../.github/workflows/release.yml) die Tests aus, baut x64 und ARM64 und hängt
die Installationsprogramme und portablen Zips an das Release an.

<details>
<summary><b>Projektstruktur</b></summary>

| Ordner | Inhalt |
|---|---|
| `src/gfx` | Das Fenster: winit, egui-winit und ein Direct3D-11-Renderer |
| `src/app` | Alles Sichtbare: Tabs, Ansichten, Vorschau, Palette, Einstellungen, Zwei-Fenster-Ansicht, Synchronisierung, Duplikate |
| `src/search` | Der Laufwerksindex, das NTFS-Journal und die Suche durch Durchlaufen der Festplatte |
| `src/archive` | ZIP, 7z, RAR, tar und ISO: auflisten, lesen, entpacken, bearbeiten |
| `src/win` | Alles, was mit Windows spricht: Auflisten, Symbole, Shell-Menü, Papierkorb, Video, PDF, Schriftarten, 3D |
| `src/core` | Reine Logik mit Tests: natürliche Sortierung, Abfragen, Formate, Zeilen-Diffs |
| `vendor/egui-winit` | egui-winit mit einem einzeiligen Fix, damit AltGr Text eingibt |

Mehr Details (auf Spanisch): [Funktionen](../../docs/FUNCIONES.md), [Architektur](../../docs/ARQUITECTURA.md), [Leistung](../../docs/RENDIMIENTO.md).

</details>

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen: siehe [CONTRIBUTING.md](../../CONTRIBUTING.md). Sicherheitsprobleme bitte vertraulich melden,
wie in [SECURITY.md](../../SECURITY.md) beschrieben.

## Danke

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  und die übrigen Crates in `Cargo.toml`.
- RAR-Archive werden mit [rarchive](https://crates.io/crates/rarchive) (MIT) gelesen, einem in Rust geschriebenen RAR-Leser.
- Die Dateityp-Symbole stammen aus [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Lizenz

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Name, Logo und Symbol von Lince Explorer liegen in `docs/marca/` und `assets/`.
