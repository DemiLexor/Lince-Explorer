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

## Nieuw in 0.1.13

- **Lince Mini**: druk in elke app op <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Spatiebalk</kbd>, zoek een bestand en sleep het direct naar Premiere, Blender of je code-editor.
- **Acties die passen bij wat je selecteert**: afbeeldingen (converteren, formaat wijzigen, comprimeren, metadata, vergelijken), archieven (inhoud bekijken, hier uitpakken, controleren) en codeprojecten (terminal, editor, Git-status en wijzigingen).
- **Mapidentiteit**: geef een map een eigen kleur, badge, pictogram en achtergrond.

De volledige lijst staat in [CHANGELOG.md](../../CHANGELOG.md).

## Functies

### Ziet eruit en voelt aan als Windows 11

De tabbladen staan helemaal bovenaan, de werkbalk loopt over de hele breedte van het venster en de zijbalk bevat je favorieten, schijven (met een balk die laat zien hoe vol ze zijn), het netwerk en kleurlabels. Lichte modus, donkere modus of wat Windows gebruikt.

**Adresbalk.** Klik op de mapnaam (of druk op <kbd>Ctrl</kbd>+<kbd>L</kbd>) en typ een pad. Je recente mappen klappen uit, en terwijl je typt stelt de balk passende submappen voor: <kbd>↑</kbd>/<kbd>↓</kbd> om te kiezen, <kbd>Tab</kbd> om aan te vullen, <kbd>Enter</kbd> om erheen te gaan. Hij accepteert ook `%VARIABLES%`, netwerkpaden en opdrachten zoals `cmd` of `code .`.

![Adresbalk met recente mappen en suggesties](../capturas/barra-direcciones.png)

**Opdrachtbalk.** Nieuwe map of tekstdocument, knippen, kopiëren, plakken, naam wijzigen, delen en verwijderen, plus de menu's **Sorteren** en **Weergave**. Wat je selecteert voegt eigen acties toe, net als in Windows: *Als bureaubladachtergrond instellen* en *Linksom/rechtsom draaien* voor afbeeldingen, *Alles uitpakken* voor archieven.

![Opdrachtbalk met het menu Sorteren](../capturas/barra-comandos.png)

### Vier manieren om een map te bekijken

**Lijst** met sorteerbare kolommen waarvan je de breedte kunt aanpassen, en het detailvenster rechts.

![Lijstweergave met het detailvenster](../capturas/principal.png)

**Pictogrammen** met echte miniaturen: foto's, video's, PDF, Office-documenten en 3D-modellen. Elk bestand houdt zijn gewone pictogram of miniatuur, met een kleine badge in de hoek die in één oogopslag het type laat zien (meer dan 1.100 extensies, in de stijl van Material Icon Theme).

![Pictogrammen met miniaturen en bestandstype-badges](../capturas/iconos.png)

**Pictogramgroottes zoals in Windows**: extra groot, groot, middelgroot en klein, via het menu Weergave, of elke tussenliggende grootte met <kbd>Ctrl</kbd> + muiswiel of de schuifregelaar in de statusbalk.

![Extra grote pictogrammen en het menu Weergave](../capturas/tamanos-iconos.png)

**Kolommen**, zoals in de Finder van macOS: elke map opent in de volgende kolom, en de laatste toont een voorbeeld van het bestand.

![Kolomweergave met een voorbeeld van een JSON-bestand](../capturas/columnas.png)

**Galerij**: een groot voorbeeld bovenaan en een strook miniaturen eronder, om met <kbd>←</kbd> en <kbd>→</kbd> door foto's te bladeren.

![Galerijweergave](../capturas/galeria.png)

### Een voorbeeld van bijna alles, zonder een andere app te openen

Het detailvenster toont het bestand, en <kbd>Spatiebalk</kbd> opent het groot (Quick Look). Er hoeft geen ander programma geïnstalleerd te zijn.

**3D-modellen** (glTF/GLB, FBX, 3MF, STL en OBJ) draaien mee als je de muis eroverheen beweegt. 3MF-bestanden uit Bambu Studio, PrusaSlicer of Cura tonen de afbeelding die erin zit.

![Een 3D-model in het detailvenster](../capturas/modelo-3d.png)

**PDF** met alle pagina's, plus Word, Excel en PowerPoint.

![Een PDF in het detailvenster](../capturas/pdf.png)

**Video en audio** spelen af met geluid; in de pictogramweergave loop je door een video door de muis eroverheen te bewegen, zoals op YouTube.

![Een video in het detailvenster](../capturas/video.png)

**Code met syntaxiskleuren** (ongeveer 30 talen) en tekst, in het venster of met <kbd>Spatiebalk</kbd>.

![Quick Look van een JavaScript-bestand](../capturas/vista-rapida-codigo.png)

**Lettertypen** zonder ze te installeren, met hun naam en ontwerper.

![Voorbeeld van een lettertype](../capturas/fuente.png)

### Archieven gaan open als mappen

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) en ISO gaan open met een dubbelklik en je bladert erdoor zoals door elke andere map, met miniaturen en voorbeelden binnenin. ZIP, 7z en tar kun je van binnenuit wijzigen: plakken, naam wijzigen, verwijderen of een map toevoegen. Archieven met een wachtwoord vragen er maar één keer om.

![In een ZIP, met miniaturen](../capturas/zip.png)

RAR wordt gelezen door een lezer die in Rust is geschreven; WinRAR is niet nodig.

![In een RAR, met een codevoorbeeld](../capturas/rar.png)

**Comprimeren** naar ZIP of 7z, met een optioneel AES-256-wachtwoord.

![Drie foto's comprimeren](../capturas/comprimir.png)

### Zoeken

**Direct zoeken** op complete schijven: Lince houdt een eigen index van bestandsnamen bij (zoals Everything) en werkt die bij via het NTFS-wijzigingslogboek. Zoek in deze map, in de submappen ervan of overal.

![Zoekresultaten](../capturas/buscar.png)

**Geavanceerd zoeken** met de filterknop in het zoekvak (of <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>): type, grootte, datum, pad, tekst in bestanden en reguliere expressies, als chips om op te klikken of als woorden die je typt (`tipo:imagen tamaño:>60kb`). Sla een zoekopdracht op en die blijft in de zijbalk staan.

![Geavanceerd zoeken met filters](../capturas/busqueda-avanzada.png)

### Hulpmiddelen

Alles zit op één klik afstand in het menu **Hulpmiddelen** (de moersleutel), elk met een regel die uitlegt wat het doet.

![Het menu Hulpmiddelen](../capturas/herramientas.png)

**Twee panelen en vergelijken.** Twee mappen naast elkaar (<kbd>Ctrl</kbd>+<kbd>D</kbd>), om ertussen te kopiëren of te verplaatsen. *Vergelijken* markeert wat maar aan één kant staat of verschilt.

![Twee mappen vergelijken](../capturas/comparar.png)

**Synchroniseren** in één stap: van links naar rechts, van rechts naar links, beide kanten op of als spiegel. Voordat het iets doet, zie je wat er gekopieerd wordt.

![Twee mappen synchroniseren](../capturas/sincronizar.png)

**Duplicatenzoeker**: bestanden met dezelfde naam, grootte en inhoud, gegroepeerd op de ruimte die je zou terugwinnen. Bewaar de oudste of de nieuwste kopie en stuur de rest naar de Prullenbak.

![Duplicaten](../capturas/duplicados.png)

**Schijfgebruikkaart**: rechthoeken zo groot als de ruimte die ze innemen, gekleurd per type, met een legenda. Klik op een map om erin te gaan.

![Schijfgebruikkaart](../capturas/mapa.png)

**Mapgroottes** op aanvraag in de lijst (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![Mapgroottes in de lijst](../capturas/tamanos-carpetas.png)

**Telefoon via wifi.** Scan de QR-code met je telefoon en stuur foto's en video's naar de pc, of kies bestanden op de pc om ze op je telefoon te downloaden. Niets gaat via internet en er is geen app nodig op de telefoon.

![Bestanden van de telefoon ontvangen](../capturas/telefono.png)

**Kleurlabels** voor elk bestand en elke map, vermeld in de zijbalk zodat je alle bestanden met een label ziet.

![Kleurlabels](../capturas/etiquetas.png)

**Batchgewijs hernoemen** (<kbd>F2</kbd> met meerdere bestanden geselecteerd): zoeken en vervangen, iets ervoor of erachter toevoegen, nummeren, met een voorbeeld van elke nieuwe naam.

![Batchgewijs hernoemen](../capturas/renombrar.png)

### Opruimen en beveiligen

**Ordenen** (opdrachtbalk, naast Sorteren en Weergave): maakt één map per bestandstype en verplaatst de losse bestanden erin, op extensie (`pdf`, `html`, `jpg`…) of op soort (Afbeeldingen, Documenten, Video's, Code, 3D-modellen…). Je ziet elke map voordat er iets wordt verplaatst, bestanden die nog downloaden of geopend zijn blijven staan, en <kbd>Ctrl</kbd>+<kbd>Z</kbd> zet alles terug.

![Een map ordenen op bestandstype](../capturas/organizar.png)

**Plank** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>, of sleep er bestanden op): een bakje voor bestanden uit verschillende mappen. Kopieer of verplaats ze daarna allemaal naar de map waarin je bent, of sleep ze samen naar elke app.

![De plank met bestanden uit verschillende mappen](../capturas/estante.png)

**Automatische regels**: "alles wat in Downloads binnenkomt en een PDF is, gaat naar Documenten\PDF\\{año}". Elk bestand wordt verplaatst zodra het klaar is met downloaden, terwijl Lince open is of op de achtergrond; een regel kan ook kopiëren in plaats van verplaatsen, op een deel van de naam letten en worden toegepast op wat er al staat. Elke verplaatsing kan ongedaan worden gemaakt.

![Automatische regels](../capturas/reglas.png)

**Versleutelde kluis** (Nieuw › Versleutelde kluis): een map beveiligd met een wachtwoord die opengaat als elke andere, met voorbeelden, slepen en neerzetten en naam wijzigen binnenin. Gesloten zijn de inhoud en zelfs de bestandsnamen versleuteld (AES-256). De kluis sluit zichzelf wanneer Lince naar de achtergrond gaat, en bestanden die eruit geopend zijn worden uit de tijdelijke map gewist. Het is een standaard 7z-bestand, dus 7-Zip kan het met het wachtwoord ook openen.

![In een geopende kluis](../capturas/boveda.png)

**Vorige versies** van een bestand (rechtsklik › Vorige versies): de kopieën die Windows al bewaart, uit Bestandsgeschiedenis en volumeschaduwkopieën. Open er een, sla hem naast het bestand op of zet hem terug (de huidige gaat naar de Prullenbak). Als Windows geen kopieën bewaart, legt Lince uit hoe je Bestandsgeschiedenis aanzet.

![Vorige versies van een bestand](../capturas/versiones.png)

### Lince Mini

Druk op <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Spatiebalk</kbd> terwijl je een video bewerkt, in Blender modelleert of code schrijft: naast de muis verschijnt een klein Lince-venster, boven alles. Typ om een bestand te zoeken (of blader vanuit de plank, je recente mappen en locaties) en sleep het direct naar de app die je aan het gebruiken was. Geen vensters wisselen, geen volledige verkenner, geen verloren focus. <kbd>Ctrl</kbd>+klik kiest er meerdere om samen te slepen, <kbd>Enter</kbd> opent, <kbd>Ctrl</kbd>+<kbd>Enter</kbd> toont het bestand in de volledige Lince, en <kbd>Esc</kbd> of ergens anders klikken zet alles terug zoals het was.

![Lince Mini](../capturas/mini.png)

### Acties die passen bij wat je selecteert

Rechtsklik (of de knop die in de opdrachtbalk verschijnt) zet bovenaan wat zinvol is voor de selectie, zonder submenu's en zonder opties die niet van toepassing zijn:

- **Afbeeldingen**: converteren naar PNG, JPG, WebP, BMP, TIFF of GIF; het formaat wijzigen met een percentage of tot een maximale grootte; comprimeren als JPG; titel, auteurs, tags, opmerkingen en beoordeling bewerken; camera-, GPS- en andere metadata verwijderen zonder opnieuw te comprimeren; er twee naast elkaar vergelijken. Er wordt altijd een nieuw bestand naast het origineel gemaakt, en <kbd>Ctrl</kbd>+<kbd>Z</kbd> verwijdert het.
- **Archieven**: de inhoud bekijken, hier uitpakken (zonder extra map), uitpakken naar een map en controleren of er niets beschadigd is.
- **Codeprojecten** (Rust, Node.js, Python, .NET, Go, Unity… of elke Git-repository): een terminal openen, de map openen in VS Code, Cursor, VSCodium of Zed, de Git-status (branch, gewijzigde bestanden, laatste commit) en de wijzigingen bekijken, in kleur.

![Afbeeldingsacties in de opdrachtbalk](../capturas/acciones-imagen.png)

![Het formaat van drie foto's tegelijk wijzigen](../capturas/redimensionar.png)

![Archiefacties](../capturas/acciones-zip.png)

![Git-wijzigingen van een project](../capturas/git.png)

### Jouw mappen, op jouw manier

**Map aanpassen** (rechtsklik op een map): een kleur, een badge (afbeeldingen, muziek, code, Git, Blender, een slot…), je eigen afbeelding als pictogram, en een kleur of afbeelding als achtergrond wanneer je hem opent. Lince bewaart dit zelf, dus het werkt op elke schijf, laat de map en zijn `desktop.ini` ongemoeid, en volgt de map als je hem een andere naam geeft.

![Mappen met hun eigen kleuren en badges](../capturas/identidad.png)

![Map aanpassen](../capturas/personalizar.png)

![Een map met een eigen achtergrond](../capturas/fondo.png)

### Alle opdrachten en sneltoetsen

**Opdrachtpalet** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): typ wat je wilt doen.

![Opdrachtpalet](../capturas/paleta.png)

**Instellingen**: uiterlijk, vensterknoppen rechts of links, bestandspictogrammen, standaardweergave, zoeken, telefoon en Windows-integratie.

![Instellingen](../capturas/ajustes.png)

**Elke sneltoets is aan te passen**, en één opdracht kan er meerdere hebben.

![Sneltoetsen](../capturas/atajos.png)

### Donkere modus

![Donkere modus](../capturas/oscuro.png)

### En verder

- **Ongedaan maken en opnieuw** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) voor kopiëren, verplaatsen, naam wijzigen, verwijderen, nieuwe mappen en archieven.
- **Kopieerwachtrij** met pauze, snelheid en conflictafhandeling.
- **Tabbladen** die je kunt vastzetten, hernoemen en verslepen, en vorige en volgende met de zijknoppen van de muis.
- **Netwerk**: computers in je netwerk en gedeelde mappen, of maak verbinding met `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Het volledige contextmenu van Windows** (7-Zip, Git, antivirus, "Kopiëren naar"…) en slepen en neerzetten met elke andere app.
- **Windows-integratie** (optioneel): "Openen in Lince" in het contextmenu, <kbd>Win</kbd>+<kbd>E</kbd>, en alle mappen openen met Lince Explorer. Het past alleen `HKEY_CURRENT_USER` aan en is via Instellingen terug te draaien.
- **Altijd klaar**: als je het venster sluit, blijft het verborgen met heel weinig geheugen, zodat het vrijwel meteen weer opent.
- **Schermlezers** (Verteller, NVDA) kunnen de interface voorlezen.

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

## Toetsenbord

<details>
<summary><b>Alle sneltoetsen weergeven</b></summary>

Elke sneltoets is aan te passen in Instellingen › Sneltoetsen.

| Toetsen | Wat ze doen |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> of <kbd>F1</kbd> | Opdrachtpalet |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Spatiebalk</kbd> | Lince Mini, vanuit elke app |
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
