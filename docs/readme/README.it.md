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

## Novità della 0.1.13

- **Lince Mini**: premi <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Spazio</kbd> in qualsiasi app, trova un file e trascinalo direttamente in Premiere, Blender o nel tuo editor di codice.
- **Azioni adatte a ciò che selezioni**: immagini (converti, ridimensiona, comprimi, metadati, confronta), archivi (guarda dentro, estrai qui, verifica) e progetti di codice (terminale, editor, stato e modifiche Git).
- **Identità delle cartelle**: dai a una cartella il suo colore, badge, icona e sfondo.

L'elenco completo è in [CHANGELOG.md](../../CHANGELOG.md).

## Funzionalità

### L'aspetto e la sensazione di Windows 11

Le schede stanno in cima, la barra degli strumenti occupa tutta la larghezza della finestra e la barra laterale raccoglie i preferiti, le unità (con una barra che mostra quanto sono piene), la rete e le etichette colorate. Tema chiaro, tema scuro o quello che usa Windows.

**Barra degli indirizzi.** Fai clic sul nome della cartella (o premi <kbd>Ctrl</kbd>+<kbd>L</kbd>) e scrivi un percorso. Si apre l'elenco delle cartelle recenti e, mentre scrivi, ti suggerisce le sottocartelle corrispondenti: <kbd>↑</kbd>/<kbd>↓</kbd> per scegliere, <kbd>Tab</kbd> per completare, <kbd>Invio</kbd> per andarci. Accetta anche `%VARIABLES%`, percorsi di rete e comandi come `cmd` o `code .`.

![Barra degli indirizzi con le cartelle recenti e i suggerimenti](../capturas/barra-direcciones.png)

**Barra dei comandi.** Nuova cartella o documento di testo, taglia, copia, incolla, rinomina, condividi ed elimina, più i menu **Ordina** e **Visualizza**. Quello che selezioni aggiunge azioni proprie, come in Windows: *Imposta come sfondo del desktop* e *Ruota a sinistra/destra* per le immagini, *Estrai tutto* per gli archivi.

![Barra dei comandi con il menu Ordina](../capturas/barra-comandos.png)

### Quattro modi di vedere una cartella

**Elenco** con colonne ordinabili e ridimensionabili e il pannello dei dettagli a destra.

![Visualizzazione elenco con il pannello dei dettagli](../capturas/principal.png)

**Icone** con miniature vere: foto, video, PDF, documenti di Office e modelli 3D. Ogni file mantiene la sua solita icona o miniatura, con un piccolo badge nell'angolo che ne indica il tipo a colpo d'occhio (oltre 1.100 estensioni, nello stile di Material Icon Theme).

![Icone con miniature e badge del tipo di file](../capturas/iconos.png)

**Dimensioni delle icone come in Windows**: molto grandi, grandi, medie e piccole, dal menu Visualizza, o qualsiasi dimensione intermedia con <kbd>Ctrl</kbd> + rotellina del mouse o con il cursore nella barra di stato.

![Icone molto grandi e il menu Visualizza](../capturas/tamanos-iconos.png)

**Colonne**, come nel Finder di macOS: ogni cartella si apre nella colonna successiva e l'ultima mostra l'anteprima del file.

![Visualizzazione a colonne con l'anteprima di un JSON](../capturas/columnas.png)

**Galleria**: un'anteprima grande in alto e una striscia di miniature in basso, per scorrere le foto con <kbd>←</kbd> e <kbd>→</kbd>.

![Visualizzazione galleria](../capturas/galeria.png)

### Anteprima di quasi tutto, senza aprire un'altra app

Il pannello dei dettagli mostra il file e <kbd>Spazio</kbd> lo apre in grande (Quick Look). Non serve installare nessun altro programma.

**Modelli 3D** (glTF/GLB, FBX, 3MF, STL e OBJ) che ruotano quando ci passi sopra con il mouse. I file 3MF di Bambu Studio, PrusaSlicer o Cura mostrano l'immagine che contengono.

![Un modello 3D nel pannello dei dettagli](../capturas/modelo-3d.png)

**PDF** con tutte le pagine, più Word, Excel e PowerPoint.

![Un PDF nel pannello dei dettagli](../capturas/pdf.png)

**Video e audio** si riproducono con il sonoro; nella visualizzazione a icone, passando il mouse su un video lo scorri, come su YouTube.

![Un video nel pannello dei dettagli](../capturas/video.png)

**Codice con evidenziazione della sintassi** (circa 30 linguaggi) e testo, nel pannello o con <kbd>Spazio</kbd>.

![Quick Look su un file JavaScript](../capturas/vista-rapida-codigo.png)

**Font** senza installarli, con nome e autore.

![Anteprima di un font](../capturas/fuente.png)

### Gli archivi si aprono come cartelle

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) e ISO si aprono con un doppio clic e si sfogliano come qualsiasi cartella, con miniature e anteprime all'interno. ZIP, 7z e tar si possono modificare dall'interno: incolla, rinomina, elimina o aggiungi una cartella. Gli archivi protetti da password la chiedono una sola volta.

![Dentro uno ZIP, con le miniature](../capturas/zip.png)

I RAR vengono letti da un lettore scritto in Rust; WinRAR non serve.

![Dentro un RAR, con l'anteprima di un codice](../capturas/rar.png)

**Comprimi** in ZIP o 7z, con una password AES-256 facoltativa.

![Comprimere tre foto](../capturas/comprimir.png)

### Ricerca

**Ricerca istantanea** su intere unità: Lince mantiene un proprio indice dei nomi dei file (come Everything) e lo aggiorna dal journal delle modifiche NTFS. Cerca in questa cartella, nelle sue sottocartelle o ovunque.

![Risultati della ricerca](../capturas/buscar.png)

**Ricerca avanzata** con il pulsante dei filtri nella casella di ricerca (o <kbd>Ctrl</kbd>+<kbd>Maiusc</kbd>+<kbd>F</kbd>): tipo, dimensione, data, percorso, testo all'interno dei file ed espressioni regolari, come chip su cui fare clic o come parole da scrivere (`tipo:imagen tamaño:>60kb`). Salva una ricerca e resterà nella barra laterale.

![Ricerca avanzata con filtri](../capturas/busqueda-avanzada.png)

### Strumenti

Tutto è a portata di clic nel menu **Strumenti** (la chiave inglese), ognuno con una riga che spiega cosa fa.

![Il menu Strumenti](../capturas/herramientas.png)

**Doppio pannello e confronto.** Due cartelle affiancate (<kbd>Ctrl</kbd>+<kbd>D</kbd>), per copiare o spostare dall'una all'altra. *Confronta* segnala ciò che si trova solo da un lato o che è diverso.

![Confronto tra due cartelle](../capturas/comparar.png)

**Sincronizza** in un solo passaggio: da sinistra a destra, da destra a sinistra, in entrambi i sensi o a specchio. Prima di procedere mostra cosa verrà copiato.

![Sincronizzare due cartelle](../capturas/sincronizar.png)

**Ricerca dei duplicati**: file con lo stesso nome, dimensione e contenuto, raggruppati in base allo spazio che recupereresti. Tieni la copia più vecchia o la più recente e manda il resto nel Cestino.

![Duplicati](../capturas/duplicados.png)

**Mappa dell'uso del disco**: rettangoli grandi quanto lo spazio che occupano, colorati per tipo, con una legenda. Fai clic su una cartella per entrarci.

![Mappa dell'uso del disco](../capturas/mapa.png)

**Dimensioni delle cartelle** su richiesta nell'elenco (<kbd>Ctrl</kbd>+<kbd>Maiusc</kbd>+<kbd>S</kbd>).

![Dimensioni delle cartelle nell'elenco](../capturas/tamanos-carpetas.png)

**Telefono via Wi-Fi.** Inquadra il codice QR con il telefono e invia foto e video al PC, oppure scegli dei file sul PC per scaricarli sul telefono. Niente passa per Internet e sul telefono non serve nessuna app.

![Ricevere file dal telefono](../capturas/telefono.png)

**Etichette colorate** per qualsiasi file o cartella, elencate nella barra laterale per vedere tutti i file con una certa etichetta.

![Etichette colorate](../capturas/etiquetas.png)

**Rinomina multipla** (<kbd>F2</kbd> con più file selezionati): trova e sostituisci, aggiungi prima o dopo, numera, con l'anteprima di ogni nuovo nome.

![Rinomina multipla](../capturas/renombrar.png)

### Riordinare e proteggere

**Organizza** (barra dei comandi, accanto a Ordina e Visualizza): crea una cartella per ogni tipo di file e vi sposta i file sparsi, per estensione (`pdf`, `html`, `jpg`…) o per genere (Immagini, Documenti, Video, Codice, Modelli 3D…). Vedi ogni cartella prima che qualcosa venga spostato, i file ancora in download o aperti restano dove sono e <kbd>Ctrl</kbd>+<kbd>Z</kbd> rimette tutto a posto.

![Organizzare una cartella per tipo di file](../capturas/organizar.png)

**Scaffale** (<kbd>Ctrl</kbd>+<kbd>Maiusc</kbd>+<kbd>E</kbd>, o trascinandoci sopra dei file): un vassoio per file di cartelle diverse. Poi copiali o spostali tutti nella cartella in cui ti trovi, oppure trascinali insieme in qualsiasi app.

![Lo scaffale con file da più cartelle](../capturas/estante.png)

**Regole automatiche**: "tutto ciò che arriva in Download, se è un PDF, va in Documenti\PDF\\{año}". Ogni file viene spostato quando ha finito di scaricarsi, con Lince aperto o in background; una regola può anche copiare invece di spostare, cercare una parte del nome ed essere applicata a ciò che c'è già. Ogni spostamento si può annullare.

![Regole automatiche](../capturas/reglas.png)

**Cassaforte cifrata** (Nuovo › Cassaforte cifrata): una cartella protetta da password che si apre come qualsiasi altra, con anteprime, trascina e rilascia e rinomina al suo interno. Da chiusa, il contenuto e perfino i nomi dei file sono cifrati (AES-256). Si chiude da sola quando Lince va in background e i file aperti da lì vengono cancellati dalla cartella temporanea. È un normale file 7z, quindi anche 7-Zip può aprirlo con la password.

![Dentro una cassaforte aperta](../capturas/boveda.png)

**Versioni precedenti** di un file (clic destro › Versioni precedenti): le copie che Windows conserva già, dalla Cronologia file e dagli snapshot del volume. Aprine una, salvala accanto al file o ripristinala (quella attuale va nel Cestino). Se Windows non conserva copie, Lince spiega come attivare la Cronologia file.

![Versioni precedenti di un file](../capturas/versiones.png)

### Lince Mini

Premi <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Spazio</kbd> mentre monti un video, modelli in Blender o scrivi codice: accanto al mouse appare una piccola finestra di Lince, sopra tutto. Scrivi per trovare un file (o sfoglia dallo scaffale, dalle cartelle recenti e dai luoghi) e trascinalo direttamente nell'app che stavi usando. Niente cambi di finestra, niente explorer completo, niente concentrazione persa. <kbd>Ctrl</kbd>+clic ne sceglie diversi da trascinare insieme, <kbd>Invio</kbd> apre, <kbd>Ctrl</kbd>+<kbd>Invio</kbd> mostra il file nel Lince completo, e <kbd>Esc</kbd> o un clic in qualsiasi altro punto rimette tutto com'era.

![Lince Mini](../capturas/mini.png)

### Azioni adatte a ciò che selezioni

Il clic destro (o il pulsante che compare nella barra dei comandi) mette in cima ciò che ha senso per la selezione, senza sottomenu e senza opzioni che non c'entrano:

- **Immagini**: converti in PNG, JPG, WebP, BMP, TIFF o GIF; ridimensiona in percentuale o a una dimensione massima; comprimi come JPG; modifica titolo, autori, tag, commenti e valutazione; rimuovi i dati della fotocamera, il GPS e gli altri metadati senza ricomprimere; confrontane due affiancate. Viene sempre creato un nuovo file accanto all'originale, e <kbd>Ctrl</kbd>+<kbd>Z</kbd> lo elimina.
- **Archivi**: guarda dentro, estrai qui (senza cartelle in più), estrai in una cartella e verifica che niente sia danneggiato.
- **Progetti di codice** (Rust, Node.js, Python, .NET, Go, Unity… o qualsiasi repository Git): apri un terminale, apri la cartella in VS Code, Cursor, VSCodium o Zed, guarda lo stato di Git (branch, file modificati, ultimo commit) e le modifiche, a colori.

![Azioni per le immagini nella barra dei comandi](../capturas/acciones-imagen.png)

![Ridimensionare tre foto in una volta](../capturas/redimensionar.png)

![Azioni per gli archivi](../capturas/acciones-zip.png)

![Modifiche Git di un progetto](../capturas/git.png)

### Le tue cartelle, a modo tuo

**Personalizza cartella** (clic destro su una cartella): un colore, un badge (immagini, musica, codice, Git, Blender, un lucchetto…), una tua immagine come icona, e un colore o un'immagine come sfondo quando la apri. Lo conserva Lince stesso, quindi funziona su qualsiasi unità, non tocca la cartella né il suo `desktop.ini`, e segue la cartella quando la rinomini.

![Cartelle con i loro colori e badge](../capturas/identidad.png)

![Personalizza cartella](../capturas/personalizar.png)

![Una cartella con il suo sfondo](../capturas/fondo.png)

### Tutti i comandi e le scorciatoie

**Tavolozza dei comandi** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): scrivi quello che vuoi fare.

![Tavolozza dei comandi](../capturas/paleta.png)

**Impostazioni**: aspetto, pulsanti della finestra a destra o a sinistra, icone dei file, visualizzazione predefinita, ricerca, telefono e integrazione con Windows.

![Impostazioni](../capturas/ajustes.png)

**Ogni scorciatoia da tastiera si può cambiare**, e un comando può averne più di una.

![Scorciatoie da tastiera](../capturas/atajos.png)

### Tema scuro

![Tema scuro](../capturas/oscuro.png)

### E inoltre

- **Annulla e ripeti** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) per copia, spostamento, rinomina, eliminazione, nuove cartelle e archivi.
- **Coda di copia** con pausa, velocità e gestione dei conflitti.
- **Schede** che puoi fissare, rinominare e riordinare, e avanti e indietro con i tasti laterali del mouse.
- **Rete**: i computer della tua rete e le cartelle condivise, oppure connettiti a `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Il menu contestuale completo di Windows** (7-Zip, Git, antivirus, "Invia a"…) e il trascina e rilascia con qualsiasi altra app.
- **Integrazione con Windows** (facoltativa): "Apri in Lince" nel menu contestuale, <kbd>Win</kbd>+<kbd>E</kbd> e l'apertura di tutte le cartelle con Lince Explorer. Tocca solo `HKEY_CURRENT_USER` e si annulla dalle Impostazioni.
- **Sempre pronto**: chiudendo la finestra resta nascosto usando pochissima memoria, così si riapre quasi all'istante.
- **Le utilità per la lettura dello schermo** (Assistente vocale, NVDA) possono leggere l'interfaccia.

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

## Tastiera

<details>
<summary><b>Mostra tutte le scorciatoie</b></summary>

Ogni scorciatoia si può cambiare in Impostazioni › Scorciatoie.

| Tasti | Cosa fanno |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> o <kbd>F1</kbd> | Tavolozza dei comandi |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Spazio</kbd> | Lince Mini, da qualsiasi app |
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
