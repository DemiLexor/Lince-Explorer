<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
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
  <b>Nederlands</b> ·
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

<img alt="Lince Explorer: een opensource bestandsverkenner voor Windows, geschreven in Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Een bestandsverkenner voor Windows die nooit op de schijf wacht.</b><br>
  Direct zoeken, tabbladen, twee panelen, archieven die opengaan als mappen en een voorbeeld met <kbd>Spatiebalk</kbd>.<br>
  Ziet eruit als de Finder van macOS. Vanaf nul geschreven in Rust. Open source.
</p>

<p align="center"><sub>Ontwikkeld door <b>CloudBird Technologies</b> · Gemaakt door <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>om een map met 100.000 bestanden te openen<br><sub>0,18 s na een koude start</sub></td>
    <td align="center" width="25%"><h3>12×</h3>sneller bij het kopiëren van 10.000 kleine bestanden<br><sub>2,4 s; de eigen engine van Windows: 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>om 20.000 bestanden naar de Prullenbak te sturen<br><sub>de eigen engine van Windows: 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>om 2,3 miljoen bestanden op naam te doorzoeken<br><sub>met een eigen index van je schijven</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Nieuwste versie" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 en 11, x64 en ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Geschreven in Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT-licentie" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Downloaden voor Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Downloaden voor Windows on ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Bouwen vanuit de broncode" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Een installatieprogramma voor Windows 10 en 11, zonder beheerdersrechten. Liever niets installeren? Neem dan de <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">draagbare zip</a>.</sub>
</p>

> [!NOTE]
> **De interface is voorlopig in het Spaans.** Vertalingen van de app zelf staan gepland; deze pagina is beschikbaar in 23 talen.
> Windows SmartScreen kan de eerste keer "Uw pc is beveiligd door Windows" melden, omdat de app nog niet ondertekend is: klik op
> **Meer informatie** en daarna op **Toch uitvoeren**.

## Nieuw in 0.1.0

De eerste openbare versie:

- **Direct zoeken** op complete schijven met een eigen naamindex, bijgehouden via het NTFS-wijzigingslogboek, plus filters (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, reguliere expressies met `re:`) en opgeslagen zoekopdrachten.
- **Vier weergaven**: pictogrammen met miniaturen, lijst, kolommen en galerij, met tabbladen, een zijbalk, kleurlabels en een lichte of donkere modus.
- **Voorbeeld** in het zijpaneel en Quick Look met <kbd>Spatiebalk</kbd>: afbeeldingen, video en audio met geluid, PDF, Word, Excel en PowerPoint, **code met syntaxiskleuren**, **lettertypen** zonder ze te installeren en **3D-modellen** (STL en OBJ) die meedraaien als je de muis beweegt.
- **Archieven als mappen**: ZIP, 7z, RAR, tar en ISO. ZIP, 7z en tar kun je van binnenuit bewerken; maak ZIP of 7z met AES-256-wachtwoord.
- **Twee panelen** om twee mappen te vergelijken en **in één stap te synchroniseren** (de ene kant op, de andere kant op, beide kanten op of als spiegel).
- **Kopieerwachtrij** met pauze, snelheid en conflicten, en **ongedaan maken** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) voor bijna alles.
- **Duplicatenzoeker**, **schijfgebruikkaart** en **bestanden van en naar je telefoon sturen** via het lokale netwerk met een QR-code.
- **Elke sneltoets is aan te passen**, en schermlezers (Verteller, NVDA) kunnen de interface voorlezen.

De volledige lijst staat in [CHANGELOG.md](../../CHANGELOG.md).

## Schermafbeeldingen

| | |
|---|---|
| ![Lijst met voorbeeld](../../docs/capturas/principal.png) **Lijst** met het voorbeeldpaneel | ![Pictogrammen met miniaturen](../../docs/capturas/iconos.png) **Pictogrammen** met miniaturen |
| ![Galerij](../../docs/capturas/galeria.png) **Galerij**: een groot voorbeeld en een strook miniaturen | ![Kolommen](../../docs/capturas/columnas.png) **Kolommen**, zoals in de Finder |
| ![Donkere modus met code](../../docs/capturas/oscuro-codigo.png) **Donkere modus** en code in kleur | ![Quick Look](../../docs/capturas/vista-rapida-codigo.png) **Quick Look** met <kbd>Spatiebalk</kbd> |
| ![3D-model](../../docs/capturas/modelo-3d.png) **3D-modellen** die met de muis meedraaien | ![Video](../../docs/capturas/video.png) **Video** die je doorloopt door de muis te bewegen |
| ![Vergelijken](../../docs/capturas/comparar.png) **Twee panelen** die twee mappen vergelijken | ![Synchroniseren](../../docs/capturas/sincronizar.png) **Synchroniseren** in één stap |
| ![Duplicaten](../../docs/capturas/duplicados.png) **Duplicaten** op naam, grootte en inhoud | ![Schijfkaart](../../docs/capturas/mapa.png) **Schijfgebruikkaart** |
| ![Opdrachtpalet](../../docs/capturas/paleta.png) **Opdrachtpalet** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Sneltoetsen](../../docs/capturas/atajos.png) **Instelbare sneltoetsen** |

## Hoe snel

Gemeten op één pc (Ryzen, NVMe-SSD, NVIDIA GT 1030, Windows 11), tegen de eigen engine van Windows.

| Taak | Lince Explorer | Eigen engine van Windows |
|---|--:|--:|
| Een map met 100.000 bestanden openen, app op de achtergrond | **112 ms** | |
| Een map met 100.000 bestanden openen, na een koude start | **179 ms** | |
| 10.000 bestanden van 4 KB in 100 mappen kopiëren | **2,4 s** | 30 s |
| 20.000 bestanden in 100 mappen naar de Prullenbak sturen | **9–13 ms** | 3,2 s |
| Een schijf met 2,3 miljoen items op naam doorzoeken | **24 ms** | |
| Geheugen met een map van 100.000 bestanden open | **33 MB** | |
| Geheugen verborgen op de achtergrond | **5–18 MB** | |

<details>
<summary><b>Alle metingen, en hoe ze zijn gedaan</b></summary>

#### Een map openen

Tijd vanaf het starten van de app tot de lijst van de map stilstaat: het venster wordt elke 25 ms vastgelegd met
`PrintWindow` en "klaar" is de laatste wijziging vóór 500 ms zonder wijzigingen. Mediaan van drie runs na een opwarmrun.
Venster / klaar / geheugen (de waarde van Taakbeheer). De schijfindex wordt bij een koude start niet geladen.

| Na een koude start | Lince Explorer |
|---|---|
| Lege map | 124 ms / **151 ms** / **21 MB** |
| 1.000 bestanden | 120 ms / **154 ms** / **26 MB** |
| 10.000 bestanden | 123 ms / **162 ms** / **26 MB** |
| 100.000 bestanden | 123 ms / **179 ms** / **33 MB** |

| App draait al op de achtergrond | Lince Explorer |
|---|---|
| Lege map | 90 ms / **103 ms** / **5 MB** |
| 1.000 bestanden | 94 ms / **107 ms** / **7 MB** |
| 10.000 bestanden | 90 ms / **105 ms** / **8 MB** |
| 100.000 bestanden | 98 ms / **112 ms** / **18 MB** |

#### Kopiëren en verwijderen

- 10.000 bestanden van 4 KB in 100 mappen, 8 afwisselende rondes, mediaan: Lince Explorer 2,42 s, kopieerengine van Windows
  (die van Verkenner) 29–31 s. Kleine bestanden worden op SSD's met 16 tegelijk gekopieerd, op harde schijven één voor één en op netwerkschijven met 4 tegelijk.
- 20.000 bestanden in 100 mappen naar de Prullenbak: 9–13 ms, engine van Windows 3,2 s. De bestanden worden naar de
  `$Recycle.Bin` van de schijf verplaatst in hetzelfde formaat als Windows gebruikt, zodat de Prullenbak op het bureaublad ze ziet en terugzet.

#### Zoeken

- Op naam over de hele schijf D: (2,29 miljoen items) met de index: 24 ms. Binnen één map op C:: 8 ms.
- `fecha:hoy` (vandaag) over de hele pc, vanuit het NTFS-wijzigingslogboek van drie schijven: 4.494 resultaten in 2 s.
- De index rechtstreeks opbouwen uit de NTFS Master File Table: 1,57 miljoen items op een USB-harde schijf in 137 s.

#### Waarom het zo snel is

- Een eigen Direct3D 11-venster: het eerste beeld wordt getekend door WARP (de CPU-renderer van Windows, ~10 ms) terwijl de videokaart opstart
  in een andere thread, en de kaart neemt een seconde later over zonder dat er iets op het scherm verandert.
- Pictogrammen en bestandstypen worden op schijf gecachet, dus het eerste beeld is al compleet.
- Mappen worden uitgelezen met `GetFileInformationByHandleEx` (100.000 bestanden in ~28 ms), en er draait nooit schijfwerk op de thread van het venster.
- Op de achtergrond wordt een map die je opent al uitgelezen terwijl het venster nog verborgen is, en verschijnt hij meteen volledig getekend.

</details>

## Wat het doet

- **Bladeren.** Tabbladen die je kunt vastzetten, hernoemen en verslepen, vorige en volgende met de zijknoppen van de muis, twee panelen, pictogrammen, lijst, kolommen
  en galerij, een voorbeeldpaneel, kleurlabels, "Deze pc", de Prullenbak en netwerkshares.
- **Zoeken.** Een naamindex van je schijven (zoals Everything), bijgehouden via het NTFS-logboek, met filters op type, grootte,
  datum, pad, inhoud en reguliere expressies, en opgeslagen zoekopdrachten in de zijbalk.
- **Bestanden.** Ongedaan maken en opnieuw, batchgewijs hernoemen met voorbeeld, mapgroottes op aanvraag, het volledige contextmenu van Windows, slepen en neerzetten met
  elke andere app, en een kopieerwachtrij met pauze en conflictafhandeling.
- **Archieven.** ZIP, 7z, RAR, tar en ISO gaan open als mappen; ZIP, 7z en tar kun je van binnenuit bewerken.
- **Hulpmiddelen.** Twee mappen vergelijken en synchroniseren, duplicaten vinden, een schijfgebruikkaart, en bestanden via wifi van en naar je telefoon sturen.
- **Windows.** Optioneel "Openen in Lince" in het contextmenu, <kbd>Win</kbd>+<kbd>E</kbd>, en alle mappen openen met Lince
  Explorer. Het past alleen `HKEY_CURRENT_USER` aan en is via Instellingen terug te draaien.
- **Achtergrond.** Als je het venster sluit, blijft het verborgen met heel weinig geheugen, zodat het vrijwel meteen weer opent.

<details>
<summary><b>Toetsenbord</b></summary>

Elke sneltoets is aan te passen in Instellingen › Sneltoetsen.

| Toetsen | Wat ze doen |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> of <kbd>F1</kbd> | Opdrachtpalet (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Spatiebalk</kbd> vanuit elke app) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Zoeken / geavanceerd zoeken |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Naar een map gaan |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Nieuw tabblad / tabblad sluiten |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Pictogrammen, lijst, kolommen, galerij |
| <kbd>Spatiebalk</kbd> | Quick Look |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Twee panelen / van kant wisselen |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Beide kanten vergelijken / synchroniseren |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Naar de andere kant kopiëren / verplaatsen |
| <kbd>F2</kbd> | Naam wijzigen (meerdere geselecteerd: batchgewijs hernoemen) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | Prullenbak / definitief verwijderen |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Ongedaan maken / opnieuw |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Mapgroottes / schijfgebruikkaart |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Verborgen items weergeven |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Instellingen |

</details>

## Installeren

**Installatieprogramma:** download [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (of
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) voor Windows on ARM) en voer het uit. Het installeert alleen voor jouw
gebruiker en vraagt dus niet om beheerdersrechten (je kunt ook voor "alle gebruikers" kiezen), zet Lince Explorer in het Startmenu
en laat je de Windows-integratie kiezen: "Open in Lince" in het contextmenu, Win+E en mappen standaard openen.
Verwijder het via **Instellingen → Apps**, net als elke andere app.

**Draagbaar:** download de [draagbare zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), pak hem uit waar je maar wilt en open `lince.exe`.

Vereist Windows 10 of 11. De instellingen staan in `%APPDATA%\Lince` en de zoekindex en caches in `%LOCALAPPDATA%\Lince`.

Lince Explorer is alleen voor Windows: het is gebouwd op Direct3D 11, de Windows-shell, het NTFS-logboek en de Master File Table, Media Foundation
en de Prullenbak.

<a id="build-from-source"></a>

### Bouwen vanuit de broncode

Je hebt [Rust](https://rustup.rs) 1.100 of nieuwer nodig en de C++-buildtools van Visual Studio (de MSVC-toolchain van Rust linkt ermee).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Om het installatieprogramma te bouwen, installeer je [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 of nieuwer en voer je
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` uit (het resultaat komt in `dist\`).

Als je een tag zoals `v0.2.0` pusht, voert [GitHub Actions](../../.github/workflows/release.yml) de tests uit, bouwt x64 en ARM64 en voegt
de installatieprogramma's en draagbare zips toe aan de release.

<details>
<summary><b>Projectindeling</b></summary>

| Map | Wat erin zit |
|---|---|
| `src/gfx` | Het venster: winit, egui-winit en een Direct3D 11-renderer |
| `src/app` | Alles wat je ziet: tabbladen, weergaven, voorbeeld, palet, instellingen, twee panelen, synchronisatie, duplicaten |
| `src/search` | De schijfindex, het NTFS-logboek en zoeken door de schijf af te lopen |
| `src/archive` | ZIP, 7z, RAR, tar en ISO: weergeven, lezen, uitpakken, bewerken |
| `src/win` | Alles wat met Windows praat: mappen uitlezen, pictogrammen, shellmenu, Prullenbak, video, PDF, lettertypen, 3D |
| `src/core` | Pure logica met tests: natuurlijke sortering, zoekopdrachten, formaten, regelverschillen |
| `vendor/egui-winit` | egui-winit met een fix van één regel zodat AltGr tekst typt |

Meer details (in het Spaans): [functies](../../docs/FUNCIONES.md), [architectuur](../../docs/ARQUITECTURA.md), [prestaties](../../docs/RENDIMIENTO.md).

</details>

## Bijdragen

Bugmeldingen, ideeën en pull requests zijn welkom: zie [CONTRIBUTING.md](../../CONTRIBUTING.md). Meld beveiligingsproblemen alsjeblieft privé,
zoals beschreven in [SECURITY.md](../../SECURITY.md).

## Met dank aan

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  en de overige crates in `Cargo.toml`.
- RAR-archieven worden gelezen met [rarchive](https://crates.io/crates/rarchive) (MIT), een RAR-lezer geschreven in Rust.
- De bestandstype-pictogrammen komen uit [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Licentie

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. De naam, het logo en het pictogram van Lince Explorer staan in `docs/marca/` en `assets/`.
