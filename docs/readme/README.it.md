<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Italiano</b> ·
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

<img alt="Lince Explorer: un esploratore di file open source per Windows, scritto in Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Un esploratore di file per Windows che non aspetta mai il disco.</b><br>
  Ricerca istantanea, schede, doppio pannello, archivi che si aprono come cartelle e anteprima con <kbd>Spazio</kbd>.<br>
  Somiglia al Finder di macOS. Scritto da zero in Rust. Open source.
</p>

<p align="center"><sub>Sviluppato da <b>CloudBird Technologies</b> · Creato da <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>per aprire una cartella di 100.000 file<br><sub>0,18 s con un avvio a freddo</sub></td>
    <td align="center" width="25%"><h3>12×</h3>più veloce nel copiare 10.000 file piccoli<br><sub>2,4 s; il motore di Windows: 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>per spostare 20.000 file nel Cestino<br><sub>il motore di Windows: 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>per cercare per nome tra 2,3 milioni di file<br><sub>con un indice proprio delle tue unità</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Ultima versione" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Download" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 e 11, x64 e ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Scritto in Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licenza MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Scarica per Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Scarica per Windows su ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Compila dal codice sorgente" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Un programma di installazione per Windows 10 e 11, senza bisogno di diritti di amministratore. Preferisci non installare nulla? Scarica lo <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">zip portatile</a>.</sub>
</p>

> [!NOTE]
> **Per ora l'interfaccia è in spagnolo.** Le traduzioni dell'app sono in programma; questa pagina è disponibile in 23 lingue.
> La prima volta Windows SmartScreen potrebbe mostrare "PC protetto da Windows", perché l'app non ha ancora una firma digitale: fai clic su
> **Ulteriori informazioni** e poi su **Esegui comunque**.

## Novità della 0.1.0

La prima versione pubblica:

- **Ricerca istantanea** su intere unità con un proprio indice dei nomi, sempre aggiornato tramite il journal delle modifiche NTFS, più filtri (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, espressioni regolari con `re:`) e ricerche salvate.
- **Quattro visualizzazioni**: icone con miniature, elenco, colonne e galleria, con schede, barra laterale, etichette colorate e tema chiaro o scuro.
- **Anteprima** nel pannello laterale e Quick Look con <kbd>Spazio</kbd>: immagini, video e audio con sonoro, PDF, Word, Excel e PowerPoint, **codice con evidenziazione della sintassi**, **font** senza installarli e **modelli 3D** (STL e OBJ) che ruotano muovendo il mouse.
- **Archivi come cartelle**: ZIP, 7z, RAR, tar e ISO. ZIP, 7z e tar si possono modificare dall'interno; crea ZIP o 7z con password AES-256.
- **Doppio pannello** per confrontare due cartelle e **sincronizzarle in un solo passaggio** (in un senso, nell'altro, in entrambi o a specchio).
- **Coda di copia** con pausa, velocità e conflitti, e **annulla** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) per quasi tutto.
- **Ricerca dei duplicati**, **mappa dell'uso del disco** e **invio di file da e verso il telefono** in rete locale con un codice QR.
- **Ogni scorciatoia da tastiera si può cambiare**, e le utilità per la lettura dello schermo (Assistente vocale, NVDA) possono leggere l'interfaccia.

L'elenco completo è in [CHANGELOG.md](../../CHANGELOG.md).

## Screenshot

| | |
|---|---|
| ![Elenco con anteprima](../../docs/capturas/principal.png) **Elenco** con il pannello di anteprima | ![Icone con miniature](../../docs/capturas/iconos.png) **Icone** con miniature |
| ![Galleria](../../docs/capturas/galeria.png) **Galleria**: un'anteprima grande e una striscia di miniature | ![Colonne](../../docs/capturas/columnas.png) **Colonne**, come nel Finder |
| ![Tema scuro con codice](../../docs/capturas/oscuro-codigo.png) **Tema scuro** e codice a colori | ![Quick Look](../../docs/capturas/vista-rapida-codigo.png) **Quick Look** con <kbd>Spazio</kbd> |
| ![Modello 3D](../../docs/capturas/modelo-3d.png) **Modelli 3D** che ruotano con il mouse | ![Video](../../docs/capturas/video.png) **Video** che scorri muovendo il mouse |
| ![Confronto](../../docs/capturas/comparar.png) **Doppio pannello** che confronta due cartelle | ![Sincronizzazione](../../docs/capturas/sincronizar.png) **Sincronizzazione** in un solo passaggio |
| ![Duplicati](../../docs/capturas/duplicados.png) **Duplicati** per nome, dimensione e contenuto | ![Mappa del disco](../../docs/capturas/mapa.png) **Mappa dell'uso del disco** |
| ![Tavolozza dei comandi](../../docs/capturas/paleta.png) **Tavolozza dei comandi** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Scorciatoie](../../docs/capturas/atajos.png) **Scorciatoie configurabili** |

## Quanto è veloce

Misurato su un PC (Ryzen, SSD NVMe, NVIDIA GT 1030, Windows 11), contro il motore di Windows stesso.

| Operazione | Lince Explorer | Motore di Windows |
|---|--:|--:|
| Aprire una cartella di 100.000 file, app in background | **112 ms** | |
| Aprire una cartella di 100.000 file, avvio a freddo | **179 ms** | |
| Copiare 10.000 file da 4 KB in 100 cartelle | **2,4 s** | 30 s |
| Spostare nel Cestino 20.000 file in 100 cartelle | **9–13 ms** | 3,2 s |
| Cercare per nome in un'unità da 2,3 milioni di voci | **24 ms** | |
| Memoria con una cartella di 100.000 file aperta | **33 MB** | |
| Memoria quando è nascosto in background | **5–18 MB** | |

<details>
<summary><b>Tutte le misurazioni e come sono state fatte</b></summary>

#### Aprire una cartella

Tempo dall'avvio dell'app finché l'elenco della cartella non smette di cambiare: la finestra viene catturata con
`PrintWindow` ogni 25 ms e "pronto" è l'ultimo cambiamento prima di 500 ms senza cambiamenti. Mediana di tre esecuzioni dopo un riscaldamento.
Finestra / pronto / memoria (il valore di Gestione attività). L'indice delle unità non viene caricato durante un avvio a freddo.

| Avvio a freddo | Lince Explorer |
|---|---|
| Cartella vuota | 124 ms / **151 ms** / **21 MB** |
| 1.000 file | 120 ms / **154 ms** / **26 MB** |
| 10.000 file | 123 ms / **162 ms** / **26 MB** |
| 100.000 file | 123 ms / **179 ms** / **33 MB** |

| App già in esecuzione in background | Lince Explorer |
|---|---|
| Cartella vuota | 90 ms / **103 ms** / **5 MB** |
| 1.000 file | 94 ms / **107 ms** / **7 MB** |
| 10.000 file | 90 ms / **105 ms** / **8 MB** |
| 100.000 file | 98 ms / **112 ms** / **18 MB** |

#### Copia ed eliminazione

- 10.000 file da 4 KB in 100 cartelle, 8 turni alternati, mediana: Lince Explorer 2,42 s, motore di copia di Windows
  (quello usato da Esplora file) 29–31 s. I file piccoli vengono copiati 16 alla volta su SSD, uno alla volta su dischi meccanici e 4 alla volta su unità di rete.
- 20.000 file in 100 cartelle nel Cestino: 9–13 ms, motore di Windows 3,2 s. I file vengono spostati nella cartella
  `$Recycle.Bin` dell'unità nello stesso formato usato da Windows, così il Cestino del desktop li vede e li ripristina.

#### Ricerca

- Per nome su tutta l'unità D: (2,29 milioni di voci) con l'indice: 24 ms. All'interno di una cartella di C:: 8 ms.
- `fecha:hoy` (oggi) su tutto il PC, dal journal delle modifiche NTFS di tre unità: 4.494 risultati in 2 s.
- Creazione dell'indice direttamente dalla Master File Table NTFS: 1,57 milioni di voci su un disco rigido USB in 137 s.

#### Perché è così veloce

- Una propria finestra Direct3D 11: il primo fotogramma viene disegnato da WARP (il renderer su CPU di Windows, ~10 ms) mentre la scheda video si avvia
  in un altro thread, e la scheda subentra un secondo dopo senza che nulla cambi sullo schermo.
- Icone e tipi di file sono memorizzati in cache su disco, quindi il primo fotogramma è già completo.
- Le cartelle vengono elencate con `GetFileInformationByHandleEx` (100.000 file in ~28 ms), e nessuna operazione su disco gira mai sul thread della finestra.
- In background, la cartella che apri viene elencata mentre la finestra è ancora nascosta e compare già disegnata.

</details>

## Cosa fa

- **Navigazione.** Schede che puoi fissare, rinominare e riordinare, avanti e indietro con i tasti laterali del mouse, doppio pannello, icone, elenco, colonne
  e galleria, pannello di anteprima, etichette colorate, "Questo PC", il Cestino e le condivisioni di rete.
- **Ricerca.** Un indice dei nomi delle tue unità (come Everything), sempre aggiornato tramite il journal NTFS, con filtri per tipo, dimensione,
  data, percorso, contenuto ed espressioni regolari, e ricerche salvate nella barra laterale.
- **File.** Annulla e ripeti, rinomina multipla con anteprima, dimensioni delle cartelle su richiesta, il menu contestuale completo di Windows, trascina e rilascia con
  qualsiasi altra app e una coda di copia con pausa e gestione dei conflitti.
- **Archivi.** ZIP, 7z, RAR, tar e ISO si aprono come cartelle; ZIP, 7z e tar si possono modificare dall'interno.
- **Strumenti.** Confronto e sincronizzazione di due cartelle, ricerca dei duplicati, una mappa dell'uso del disco e invio di file da e verso il telefono via Wi-Fi.
- **Windows.** Facoltativamente "Apri in Lince" nel menu contestuale, <kbd>Win</kbd>+<kbd>E</kbd> e l'apertura di tutte le cartelle con Lince
  Explorer. Tocca solo `HKEY_CURRENT_USER` e si annulla dalle Impostazioni.
- **Background.** Chiudendo la finestra resta nascosto usando pochissima memoria, così si riapre quasi all'istante.

<details>
<summary><b>Tastiera</b></summary>

Ogni scorciatoia si può cambiare in Impostazioni › Scorciatoie.

| Tasti | Cosa fanno |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> o <kbd>F1</kbd> | Tavolozza dei comandi (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Spazio</kbd> da qualsiasi app) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Maiusc</kbd>+<kbd>F</kbd> | Cerca / ricerca avanzata |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Vai a una cartella |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Nuova scheda / chiudi scheda |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Icone, elenco, colonne, galleria |
| <kbd>Spazio</kbd> | Quick Look |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Doppio pannello / cambia lato |
| <kbd>Maiusc</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Maiusc</kbd>+<kbd>Y</kbd> | Confronta / sincronizza i due lati |
| <kbd>Maiusc</kbd>+<kbd>F5</kbd> / <kbd>Maiusc</kbd>+<kbd>F6</kbd> | Copia / sposta sull'altro lato |
| <kbd>F2</kbd> | Rinomina (con più elementi selezionati: rinomina multipla) |
| <kbd>Canc</kbd> / <kbd>Maiusc</kbd>+<kbd>Canc</kbd> | Cestino / elimina definitivamente |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Annulla / ripeti |
| <kbd>Ctrl</kbd>+<kbd>Maiusc</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Maiusc</kbd>+<kbd>U</kbd> | Dimensioni delle cartelle / mappa dell'uso del disco |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Mostra elementi nascosti |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Impostazioni |

</details>

## Installazione

**Programma di installazione:** scarica [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (o
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) per Windows su ARM) ed eseguilo. Si installa solo per il tuo
utente, quindi non chiede diritti di amministratore (puoi scegliere invece "tutti gli utenti"), aggiunge Lince Explorer al menu
Start e ti lascia scegliere l'integrazione con Windows: "Open in Lince" nel menu contestuale, Win+E e l'apertura predefinita delle cartelle.
Si rimuove da **Impostazioni → App**, come qualsiasi altra app.

**Portatile:** scarica lo [zip portatile](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), estrailo dove vuoi e apri `lince.exe`.

Richiede Windows 10 o 11. Le impostazioni sono in `%APPDATA%\Lince` e l'indice di ricerca e le cache in `%LOCALAPPDATA%\Lince`.

Lince Explorer funziona solo su Windows: si basa su Direct3D 11, la shell di Windows, il journal e la Master File Table NTFS, Media Foundation
e il Cestino.

<a id="build-from-source"></a>

### Compilare dal codice sorgente

Servono [Rust](https://rustup.rs) 1.100 o successivo e gli strumenti di compilazione C++ di Visual Studio (la toolchain MSVC di Rust li usa per il linking).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Per creare il programma di installazione, installa [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 o successivo ed esegui
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (il risultato finisce in `dist\`).

Con il push di un tag come `v0.2.0`, [GitHub Actions](../../.github/workflows/release.yml) esegue i test, compila x64 e ARM64 e allega
i programmi di installazione e gli zip portatili alla release.

<details>
<summary><b>Struttura del progetto</b></summary>

| Cartella | Cosa contiene |
|---|---|
| `src/gfx` | La finestra: winit, egui-winit e un renderer Direct3D 11 |
| `src/app` | Tutto ciò che vedi: schede, visualizzazioni, anteprima, tavolozza, impostazioni, doppio pannello, sincronizzazione, duplicati |
| `src/search` | L'indice delle unità, il journal NTFS e la ricerca scorrendo il disco |
| `src/archive` | ZIP, 7z, RAR, tar e ISO: elencare, leggere, estrarre, modificare |
| `src/win` | Tutto ciò che parla con Windows: elenco dei file, icone, menu della shell, Cestino, video, PDF, font, 3D |
| `src/core` | Logica pura con test: ordinamento naturale, query, formati, differenze riga per riga |
| `vendor/egui-winit` | egui-winit con una correzione di una riga perché AltGr scriva testo |

Maggiori dettagli (in spagnolo): [funzionalità](../../docs/FUNCIONES.md), [architettura](../../docs/ARQUITECTURA.md), [prestazioni](../../docs/RENDIMIENTO.md).

</details>

## Contribuire

Segnalazioni di bug, idee e pull request sono benvenute: vedi [CONTRIBUTING.md](../../CONTRIBUTING.md). Segnala i problemi di sicurezza in privato,
come descritto in [SECURITY.md](../../SECURITY.md).

## Ringraziamenti

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  e gli altri crate in `Cargo.toml`.
- Gli archivi RAR vengono letti con [rarchive](https://crates.io/crates/rarchive) (MIT), un lettore RAR scritto in Rust.
- Le icone dei tipi di file provengono da [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Licenza

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Il nome, il logo e l'icona di Lince Explorer si trovano in `docs/marca/` e `assets/`.
