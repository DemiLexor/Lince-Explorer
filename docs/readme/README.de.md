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

## Neu in 0.1.13

- **Lince Mini**: Drücke <kbd>Strg</kbd>+<kbd>Alt</kbd>+<kbd>Leertaste</kbd> in einer beliebigen App, finde eine Datei und ziehe sie direkt in Premiere, Blender oder deinen Code-Editor.
- **Aktionen, die zur Auswahl passen**: Bilder (konvertieren, Größe ändern, komprimieren, Metadaten, vergleichen), Archive (hineinschauen, hier extrahieren, prüfen) und Code-Projekte (Terminal, Editor, Git-Status und Änderungen).
- **Ordner-Identität**: Gib einem Ordner eine eigene Farbe, ein Abzeichen, ein Symbol und einen Hintergrund.

Die vollständige Liste steht in [CHANGELOG.md](../../CHANGELOG.md).

## Funktionen

### Sieht aus und fühlt sich an wie Windows 11

Die Tabs sitzen ganz oben, die Symbolleiste erstreckt sich über das ganze Fenster und die Seitenleiste enthält deine Favoriten, Laufwerke (mit einem Balken, der zeigt, wie voll sie sind), das Netzwerk und Farbmarkierungen. Heller Modus, dunkler Modus oder das, was Windows gerade verwendet.

**Adressleiste.** Klicke auf den Ordnernamen (oder drücke <kbd>Strg</kbd>+<kbd>L</kbd>) und tippe einen Pfad ein. Deine zuletzt besuchten Ordner klappen auf, und während du tippst, schlägt sie passende Unterordner vor: <kbd>↑</kbd>/<kbd>↓</kbd> zum Auswählen, <kbd>Tab</kbd> zum Vervollständigen, <kbd>Eingabe</kbd> zum Öffnen. Sie versteht auch `%VARIABLES%`, Netzwerkpfade und Befehle wie `cmd` oder `code .`.

![Adressleiste mit zuletzt besuchten Ordnern und Vorschlägen](../capturas/barra-direcciones.png)

**Befehlsleiste.** Neuer Ordner oder Textdokument, Ausschneiden, Kopieren, Einfügen, Umbenennen, Teilen und Löschen, dazu die Menüs **Sortieren** und **Ansicht**. Je nach Auswahl kommen eigene Aktionen hinzu, wie in Windows: *Als Desktophintergrund festlegen* und *Nach links/rechts drehen* für Bilder, *Alle extrahieren* für Archive.

![Befehlsleiste mit dem Menü Sortieren](../capturas/barra-comandos.png)

### Vier Arten, einen Ordner anzuzeigen

**Liste** mit sortierbaren, in der Breite anpassbaren Spalten und dem Detailbereich rechts.

![Listenansicht mit dem Detailbereich](../capturas/principal.png)

**Symbole** mit echten Miniaturen: Fotos, Videos, PDF, Office-Dokumente und 3D-Modelle. Jede Datei behält ihr gewohntes Symbol oder ihre Miniatur, mit einem kleinen Abzeichen in der Ecke, das ihren Typ auf einen Blick zeigt (über 1.100 Dateiendungen, im Stil von Material Icon Theme).

![Symbole mit Miniaturen und Dateityp-Abzeichen](../capturas/iconos.png)

**Symbolgrößen wie in Windows**: extra groß, groß, mittel und klein, über das Menü Ansicht, oder jede Größe dazwischen mit <kbd>Strg</kbd> + Mausrad oder dem Schieberegler in der Statusleiste.

![Extra große Symbole und das Menü Ansicht](../capturas/tamanos-iconos.png)

**Spalten**, wie im Finder von macOS: Jeder Ordner öffnet sich in der nächsten Spalte, und die letzte zeigt eine Vorschau der Datei.

![Spaltenansicht mit der Vorschau einer JSON-Datei](../capturas/columnas.png)

**Galerie**: oben eine große Vorschau und darunter eine Miniaturleiste, um mit <kbd>←</kbd> und <kbd>→</kbd> durch Fotos zu blättern.

![Galerieansicht](../capturas/galeria.png)

### Vorschau für fast alles, ohne eine andere App zu öffnen

Der Detailbereich zeigt die Datei, und die <kbd>Leertaste</kbd> öffnet sie groß (Quick Look). Es muss kein weiteres Programm installiert sein.

**3D-Modelle** (glTF/GLB, FBX, 3MF, STL und OBJ) drehen sich, wenn du die Maus darüber bewegst. 3MF-Dateien aus Bambu Studio, PrusaSlicer oder Cura zeigen das Bild, das sie enthalten.

![Ein 3D-Modell im Detailbereich](../capturas/modelo-3d.png)

**PDF** mit allen Seiten, dazu Word, Excel und PowerPoint.

![Ein PDF im Detailbereich](../capturas/pdf.png)

**Video und Audio** werden mit Ton abgespielt; in der Symbolansicht spulst du durch ein Video, indem du die Maus darüber bewegst, wie bei YouTube.

![Ein Video im Detailbereich](../capturas/video.png)

**Code mit Syntaxfarben** (rund 30 Sprachen) und Text, im Detailbereich oder per <kbd>Leertaste</kbd>.

![Quick Look für eine JavaScript-Datei](../capturas/vista-rapida-codigo.png)

**Schriftarten** ohne Installation, mit Name und Urheber.

![Vorschau einer Schriftart](../capturas/fuente.png)

### Archive öffnen sich wie Ordner

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) und ISO öffnen sich per Doppelklick und lassen sich wie jeder andere Ordner durchsuchen, mit Miniaturen und Vorschau im Inneren. ZIP, 7z und tar lassen sich direkt bearbeiten: einfügen, umbenennen, löschen oder einen Ordner hinzufügen. Passwortgeschützte Archive fragen nur einmal nach dem Passwort.

![In einem ZIP, mit Miniaturen](../capturas/zip.png)

RAR wird von einem in Rust geschriebenen Leser gelesen; WinRAR ist nicht nötig.

![In einem RAR, mit einer Code-Vorschau](../capturas/rar.png)

**Komprimieren** als ZIP oder 7z, optional mit AES-256-Passwort.

![Drei Fotos komprimieren](../capturas/comprimir.png)

### Suche

**Sofortige Suche** über ganze Laufwerke: Lince führt einen eigenen Index der Dateinamen (wie Everything) und hält ihn über das NTFS-Änderungsjournal aktuell. Suche in diesem Ordner, in seinen Unterordnern oder überall.

![Suchergebnisse](../capturas/buscar.png)

**Erweiterte Suche** über die Filter-Schaltfläche im Suchfeld (oder <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>F</kbd>): Typ, Größe, Datum, Pfad, Text in Dateien und reguläre Ausdrücke, als Chips zum Anklicken oder als Wörter zum Eintippen (`tipo:imagen tamaño:>60kb`). Eine gespeicherte Suche bleibt in der Seitenleiste.

![Erweiterte Suche mit Filtern](../capturas/busqueda-avanzada.png)

### Werkzeuge

Alles ist mit einem Klick im Menü **Werkzeuge** (der Schraubenschlüssel) erreichbar, jeweils mit einer Zeile, die erklärt, was es tut.

![Das Menü Werkzeuge](../capturas/herramientas.png)

**Zwei-Fenster-Ansicht und Vergleich.** Zwei Ordner nebeneinander (<kbd>Strg</kbd>+<kbd>D</kbd>), um zwischen ihnen zu kopieren oder zu verschieben. *Vergleichen* markiert, was nur auf einer Seite liegt oder sich unterscheidet.

![Zwei Ordner vergleichen](../capturas/comparar.png)

**Synchronisieren** in einem Schritt: von links nach rechts, von rechts nach links, in beide Richtungen oder als Spiegelung. Vorher wird angezeigt, was kopiert wird.

![Zwei Ordner synchronisieren](../capturas/sincronizar.png)

**Duplikatsuche**: Dateien mit gleichem Namen, gleicher Größe und gleichem Inhalt, gruppiert nach dem Speicherplatz, den du zurückgewinnen würdest. Behalte die älteste oder die neueste Kopie und schicke den Rest in den Papierkorb.

![Duplikate](../capturas/duplicados.png)

**Speicherbelegungskarte**: Rechtecke so groß wie der belegte Platz, nach Typ eingefärbt, mit Legende. Klicke auf einen Ordner, um hineinzugehen.

![Speicherbelegungskarte](../capturas/mapa.png)

**Ordnergrößen** auf Wunsch in der Liste (<kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>S</kbd>).

![Ordnergrößen in der Liste](../capturas/tamanos-carpetas.png)

**Handy per WLAN.** Scanne den QR-Code mit dem Handy und schicke Fotos und Videos an den PC, oder wähle Dateien auf dem PC aus, um sie auf das Handy herunterzuladen. Nichts geht über das Internet, und auf dem Handy ist keine App nötig.

![Dateien vom Handy empfangen](../capturas/telefono.png)

**Farbmarkierungen** für jede Datei und jeden Ordner, in der Seitenleiste aufgelistet, um alle Dateien mit einer Markierung zu sehen.

![Farbmarkierungen](../capturas/etiquetas.png)

**Massenumbenennung** (<kbd>F2</kbd> bei mehreren ausgewählten Dateien): Suchen und Ersetzen, vorn oder hinten anfügen, nummerieren, mit einer Vorschau jedes neuen Namens.

![Massenumbenennung](../capturas/renombrar.png)

### Aufräumen und schützen

**Organisieren** (Befehlsleiste, neben Sortieren und Ansicht): legt für jeden Dateityp einen Ordner an und verschiebt die losen Dateien hinein, nach Erweiterung (`pdf`, `html`, `jpg`…) oder nach Art (Bilder, Dokumente, Videos, Code, 3D-Modelle…). Du siehst jeden Ordner, bevor irgendetwas verschoben wird, Dateien, die noch heruntergeladen werden oder geöffnet sind, bleiben, wo sie sind, und <kbd>Strg</kbd>+<kbd>Z</kbd> stellt alles wieder her.

![Einen Ordner nach Dateityp organisieren](../capturas/organizar.png)

**Ablage** (<kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>E</kbd>, oder Dateien daraufziehen): eine Sammelstelle für Dateien aus verschiedenen Ordnern. Danach kopierst oder verschiebst du sie alle in den Ordner, in dem du gerade bist, oder ziehst sie gemeinsam in eine beliebige App.

![Die Ablage mit Dateien aus mehreren Ordnern](../capturas/estante.png)

**Automatische Regeln**: „Was in Downloads landet, kommt nach Dokumente\PDF\\{año}, wenn es ein PDF ist“. Jede Datei wird verschoben, sobald sie fertig heruntergeladen ist, während Lince geöffnet ist oder im Hintergrund läuft; eine Regel kann auch kopieren statt verschieben, auf einen Teil des Namens reagieren und auf bereits Vorhandenes angewendet werden. Jede Verschiebung lässt sich rückgängig machen.

![Automatische Regeln](../capturas/reglas.png)

**Verschlüsselter Tresor** (Neu › Verschlüsselter Tresor): ein passwortgeschützter Ordner, der sich wie jeder andere öffnen lässt, mit Vorschauen, Drag & Drop und Umbenennen darin. Geschlossen sind sein Inhalt und sogar die Dateinamen verschlüsselt (AES-256). Er schließt sich selbst, wenn Lince in den Hintergrund geht, und daraus geöffnete Dateien werden aus dem temporären Ordner gelöscht. Es ist eine gewöhnliche 7z-Datei, also kann auch 7-Zip sie mit dem Passwort öffnen.

![In einem geöffneten Tresor](../capturas/boveda.png)

**Vorgängerversionen** einer Datei (Rechtsklick › Vorgängerversionen): die Kopien, die Windows ohnehin aufbewahrt, aus dem Dateiversionsverlauf und den Volumeschattenkopien. Öffne eine, speichere sie neben der Datei oder stelle sie wieder her (die aktuelle wandert in den Papierkorb). Wenn Windows keine Kopien aufbewahrt, wird erklärt, wie du den Dateiversionsverlauf einschaltest.

![Vorgängerversionen einer Datei](../capturas/versiones.png)

### Lince Mini

Drücke <kbd>Strg</kbd>+<kbd>Alt</kbd>+<kbd>Leertaste</kbd>, während du ein Video schneidest, in Blender modellierst oder Code schreibst: Neben der Maus erscheint ein kleines Lince-Fenster, über allem anderen. Tippe, um eine Datei zu finden (oder stöbere in der Ablage, deinen zuletzt besuchten Ordnern und Orten), und ziehe sie direkt in die App, mit der du gerade gearbeitet hast. Kein Fensterwechsel, kein vollständiger Explorer, kein verlorener Fokus. <kbd>Strg</kbd>+Klick wählt mehrere aus, um sie zusammen zu ziehen, <kbd>Eingabe</kbd> öffnet, <kbd>Strg</kbd>+<kbd>Eingabe</kbd> zeigt die Datei im vollständigen Lince, und <kbd>Esc</kbd> oder ein Klick irgendwo anders stellt alles wieder so her, wie es war.

![Lince Mini](../capturas/mini.png)

### Aktionen, die zur Auswahl passen

Ein Rechtsklick (oder die Schaltfläche, die in der Befehlsleiste erscheint) zeigt ganz oben, was für die Auswahl sinnvoll ist, ohne Untermenüs und ohne Optionen, die nicht passen:

- **Bilder**: in PNG, JPG, WebP, BMP, TIFF oder GIF konvertieren; die Größe prozentual oder auf eine Maximalgröße ändern; als JPG komprimieren; Titel, Autoren, Markierungen, Kommentare und Bewertung bearbeiten; Kamera-, GPS- und andere Metadaten ohne erneutes Komprimieren entfernen; zwei nebeneinander vergleichen. Es wird immer eine neue Datei neben dem Original erstellt, und <kbd>Strg</kbd>+<kbd>Z</kbd> entfernt sie wieder.
- **Archive**: hineinschauen, hier extrahieren (ohne zusätzlichen Ordner), in einen Ordner extrahieren und prüfen, ob nichts beschädigt ist.
- **Code-Projekte** (Rust, Node.js, Python, .NET, Go, Unity… oder jedes Git-Repository): ein Terminal öffnen, den Ordner in VS Code, Cursor, VSCodium oder Zed öffnen, den Git-Status (Branch, geänderte Dateien, letzter Commit) und die Änderungen farbig anzeigen.

![Bildaktionen in der Befehlsleiste](../capturas/acciones-imagen.png)

![Größe von drei Fotos auf einmal ändern](../capturas/redimensionar.png)

![Archivaktionen](../capturas/acciones-zip.png)

![Git-Änderungen eines Projekts](../capturas/git.png)

### Deine Ordner, wie du sie willst

**Ordner anpassen** (Rechtsklick auf einen Ordner): eine Farbe, ein Abzeichen (Bilder, Musik, Code, Git, Blender, ein Schloss…), ein eigenes Bild als Symbol und eine Farbe oder ein Bild als Hintergrund, wenn du ihn öffnest. Lince speichert das selbst, daher funktioniert es auf jedem Laufwerk, rührt weder den Ordner noch seine `desktop.ini` an und folgt dem Ordner, wenn du ihn umbenennst.

![Ordner mit eigenen Farben und Abzeichen](../capturas/identidad.png)

![Ordner anpassen](../capturas/personalizar.png)

![Ein Ordner mit eigenem Hintergrund](../capturas/fondo.png)

### Alle Befehle und Tastenkürzel

**Befehlspalette** (<kbd>Strg</kbd>+<kbd>P</kbd>): Tippe ein, was du tun möchtest.

![Befehlspalette](../capturas/paleta.png)

**Einstellungen**: Darstellung, Fensterschaltflächen rechts oder links, Dateisymbole, Standardansicht, Suche, Handy und Windows-Integration.

![Einstellungen](../capturas/ajustes.png)

**Jedes Tastenkürzel lässt sich ändern**, und ein Befehl kann mehrere haben.

![Tastenkürzel](../capturas/atajos.png)

### Dunkler Modus

![Dunkler Modus](../capturas/oscuro.png)

### Außerdem

- **Rückgängig und Wiederholen** (<kbd>Strg</kbd>+<kbd>Z</kbd> / <kbd>Strg</kbd>+<kbd>Y</kbd>) für Kopieren, Verschieben, Umbenennen, Löschen, neue Ordner und Archive.
- **Kopierwarteschlange** mit Pause, Geschwindigkeit und Konfliktbehandlung.
- **Tabs**, die sich anheften, umbenennen und umsortieren lassen, sowie Zurück und Vorwärts mit den Seitentasten der Maus.
- **Netzwerk**: Computer in deinem Netzwerk und freigegebene Ordner, oder verbinde dich mit `\\server` (<kbd>Strg</kbd>+<kbd>K</kbd>).
- **Das vollständige Windows-Kontextmenü** (7-Zip, Git, Virenschutz, „Senden an“…) und Drag & Drop mit jeder anderen App.
- **Windows-Integration** (optional): „In Lince öffnen“ im Kontextmenü, <kbd>Win</kbd>+<kbd>E</kbd> und das Öffnen aller Ordner mit Lince Explorer. Es ändert nur `HKEY_CURRENT_USER` und lässt sich in den Einstellungen rückgängig machen.
- **Immer bereit**: Beim Schließen bleibt das Fenster mit sehr wenig Arbeitsspeicher versteckt und öffnet sich daher fast sofort wieder.
- **Screenreader** (Sprachausgabe, NVDA) können die Oberfläche vorlesen.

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

## Tastatur

<details>
<summary><b>Alle Tastenkürzel anzeigen</b></summary>

Jedes Tastenkürzel lässt sich unter Einstellungen › Tastenkürzel ändern.

| Tasten | Funktion |
|---|---|
| <kbd>Strg</kbd>+<kbd>P</kbd> oder <kbd>F1</kbd> | Befehlspalette |
| <kbd>Strg</kbd>+<kbd>Alt</kbd>+<kbd>Leertaste</kbd> | Lince Mini, aus jeder App |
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
