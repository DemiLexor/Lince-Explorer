<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>繁體中文</b> ·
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

<img alt="Lince Explorer：以 Rust 撰寫的開源 Windows 檔案總管" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>一款從不等待磁碟的 Windows 檔案總管。</b><br>
  即時搜尋、分頁、雙窗格、像資料夾一樣開啟的壓縮檔，按 <kbd>Space</kbd> 即可預覽。<br>
  外觀就像 macOS 的 Finder。以 Rust 從零打造。開放原始碼。
</p>

<p align="center"><sub>由 <b>CloudBird Technologies</b> 開發 · 作者 <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.11 s</h3>開啟含 100,000 個檔案的資料夾<br><sub>冷啟動時為 0.18 s</sub></td>
    <td align="center" width="25%"><h3>12×</h3>複製 10,000 個小檔案的速度提升<br><sub>2.4 s，Windows 內建引擎：30 s</sub></td>
    <td align="center" width="25%"><h3>0.01 s</h3>將 20,000 個檔案移至資源回收筒<br><sub>Windows 內建引擎：3.2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>依名稱搜尋 230 萬個檔案<br><sub>使用自建的磁碟機索引</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="下載次數" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 與 11，x64 與 ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="以 Rust 撰寫" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT 授權" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="下載 Windows 版（x64）" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="下載 Windows on ARM 版（ARM64）" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="從原始碼建置" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>適用於 Windows 10 與 11 的安裝程式，不需要系統管理員權限。不想安裝？可以下載<a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">可攜式 zip</a>。</sub>
</p>

> [!NOTE]
> **介面目前為西班牙文。** 應用程式本身的多語系翻譯已在規劃中；本頁面提供 23 種語言版本。
> 第一次執行時，Windows SmartScreen 可能會顯示「Windows 已保護您的電腦」，因為應用程式尚未進行程式碼簽署：請按一下
> **其他資訊**，再按 **仍要執行**。

## 0.1.13 版新功能

- **Lince Mini**：在任何應用程式中按 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>，找到檔案後直接拖進 Premiere、Blender 或你的程式碼編輯器。
- **隨選取內容而變的動作**：圖片（轉換、調整大小、壓縮、中繼資料、比較）、壓縮檔（查看內容、解壓縮到這裡、檢查）和程式碼專案（終端機、編輯器、Git 狀態與變更）。
- **資料夾個人化**：為資料夾設定專屬的顏色、徽章、圖示和背景。

完整清單請見 [CHANGELOG.md](../../CHANGELOG.md)。

## 功能

### 外觀與操作都像 Windows 11

分頁位於最上方，工具列橫跨整個視窗，側邊欄收納我的最愛、磁碟機（附有顯示使用量的長條）、網路與色彩標籤。可使用淺色模式、深色模式，或跟隨 Windows 的設定。

**網址列。** 按一下資料夾名稱（或按 <kbd>Ctrl</kbd>+<kbd>L</kbd>）即可輸入路徑。最近的資料夾會以下拉清單顯示，輸入時也會建議相符的子資料夾：以 <kbd>↑</kbd>/<kbd>↓</kbd> 選擇、<kbd>Tab</kbd> 自動完成、<kbd>Enter</kbd> 前往。也支援 `%VARIABLES%`、網路路徑，以及 `cmd` 或 `code .` 等命令。

![顯示最近資料夾與建議的網址列](../capturas/barra-direcciones.png)

**命令列。** 新增資料夾或文字文件、剪下、複製、貼上、重新命名、分享與刪除，另有**排序**與**檢視**選單。和 Windows 一樣，選取的項目會帶出專屬動作：圖片有*設定為桌面背景*與*向左/向右旋轉*，壓縮檔有*全部解壓縮*。

![開啟排序選單的命令列](../capturas/barra-comandos.png)

### 四種檢視資料夾的方式

**清單**：欄位可排序、可調整寬度，右側是詳細資料窗格。

![含詳細資料窗格的清單檢視](../capturas/principal.png)

**圖示**：顯示真正的縮圖，包括相片、影片、PDF、Office 文件與 3D 模型。每個檔案都保留平常的圖示或縮圖，角落的小標記讓你一眼看出檔案類型（支援超過 1,100 種副檔名，風格參照 Material Icon Theme）。

![含縮圖與檔案類型標記的圖示](../capturas/iconos.png)

**與 Windows 相同的圖示大小**：從檢視選單選擇超大、大、中、小圖示，也可以用 <kbd>Ctrl</kbd> + 滑鼠滾輪或狀態列中的滑桿調整成介於其間的任何大小。

![超大圖示與檢視選單](../capturas/tamanos-iconos.png)

**欄位**，就像 macOS 的 Finder：每個資料夾會在下一欄開啟，最後一欄預覽檔案。

![含 JSON 預覽的欄位檢視](../capturas/columnas.png)

**圖庫**：上方是大型預覽，下方是一排縮圖，可用 <kbd>←</kbd> 與 <kbd>→</kbd> 瀏覽相片。

![圖庫檢視](../capturas/galeria.png)

### 幾乎什麼都能預覽，無須開啟其他應用程式

詳細資料窗格會顯示檔案，按 <kbd>Space</kbd> 則放大開啟（Quick Look）。無須安裝其他程式。

**3D 模型**（glTF/GLB、FBX、3MF、STL 與 OBJ）會隨滑鼠移動而旋轉。來自 Bambu Studio、PrusaSlicer 或 Cura 的 3MF 檔案會顯示其內附的圖片。

![詳細資料窗格中的 3D 模型](../capturas/modelo-3d.png)

**PDF** 可檢視每一頁，也支援 Word、Excel 與 PowerPoint。

![詳細資料窗格中的 PDF](../capturas/pdf.png)

**影片與音訊**可帶聲音播放；在圖示檢視中，滑鼠在影片上移動即可拖曳預覽，就像 YouTube 一樣。

![詳細資料窗格中的影片](../capturas/video.png)

**語法上色的程式碼**（約 30 種語言）與文字，可在窗格中檢視，也可按 <kbd>Space</kbd> 檢視。

![JavaScript 檔案的快速查看](../capturas/vista-rapida-codigo.png)

**字型**無須安裝即可檢視，並顯示名稱與作者。

![字型預覽](../capturas/fuente.png)

### 壓縮檔像資料夾一樣開啟

ZIP、RAR、7z、tar（.tar.gz、.tar.xz、.tar.bz2）與 ISO 按兩下即可開啟，並像一般資料夾一樣瀏覽，內部同樣有縮圖與預覽。ZIP、7z 與 tar 可直接在內部修改：貼上、重新命名、刪除或新增資料夾。有密碼的壓縮檔只會詢問一次密碼。

![ZIP 內部，含縮圖](../capturas/zip.png)

RAR 由以 Rust 撰寫的讀取器讀取，不需要 WinRAR。

![RAR 內部，含程式碼預覽](../capturas/rar.png)

**壓縮**為 ZIP 或 7z，可選擇設定 AES-256 密碼。

![壓縮三張相片](../capturas/comprimir.png)

### 搜尋

在整個磁碟機中**即時搜尋**：Lince 維護自己的檔名索引（類似 Everything），並透過 NTFS 變更日誌更新。可在目前資料夾、其子資料夾或所有位置中搜尋。

![搜尋結果](../capturas/buscar.png)

**進階搜尋**：按一下搜尋方塊中的篩選按鈕（或按 <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>），可依類型、大小、日期、路徑、檔案內文字與規則運算式篩選，既可點選篩選標籤，也可直接輸入文字（`tipo:imagen tamaño:>60kb`）。儲存的搜尋會保留在側邊欄中。

![含篩選條件的進階搜尋](../capturas/busqueda-avanzada.png)

### 工具

所有工具都在**工具**選單（扳手圖示）中，按一下即可使用，每一項都附有一行說明。

![工具選單](../capturas/herramientas.png)

**雙窗格與比較。** 兩個資料夾並排顯示（<kbd>Ctrl</kbd>+<kbd>D</kbd>），方便在兩者之間複製或移動。*比較*會標示只存在於一側或有差異的項目。

![比較兩個資料夾](../capturas/comparar.png)

**一步完成同步**：從左到右、從右到左、雙向或鏡像。執行前會先顯示將要複製的內容。

![同步兩個資料夾](../capturas/sincronizar.png)

**重複檔案搜尋**：找出名稱、大小與內容皆相同的檔案，並依可釋放的空間分組。保留最舊或最新的副本，其餘移至資源回收筒。

![重複檔案](../capturas/duplicados.png)

**磁碟使用量地圖**：矩形大小與所佔空間成正比，依類型上色並附有圖例。按一下資料夾即可進入。

![磁碟使用量地圖](../capturas/mapa.png)

**資料夾大小**：依需求在清單中計算（<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>）。

![清單中的資料夾大小](../capturas/tamanos-carpetas.png)

**透過 Wi-Fi 連接手機。** 用手機掃描 QR 碼，就能把相片和影片傳到電腦，或在電腦上選取檔案下載到手機。資料不經過網際網路，手機上也不需要安裝任何應用程式。

![從手機接收檔案](../capturas/telefono.png)

**色彩標籤**可用於任何檔案或資料夾，並列在側邊欄中，方便檢視帶有某個標籤的所有檔案。

![色彩標籤](../capturas/etiquetas.png)

**批次重新命名**（選取多個檔案後按 <kbd>F2</kbd>）：尋找與取代、在前方或後方加入文字、編號，並可預覽每個新名稱。

![批次重新命名](../capturas/renombrar.png)

### 整理與保護

**整理**（命令列上，排序與檢視旁邊）：為每種檔案類型建立一個資料夾，並把零散的檔案移進去，可依副檔名（`pdf`、`html`、`jpg`…）或依種類（圖片、文件、影片、程式碼、3D 模型…）。移動之前你會先看到每一個資料夾，仍在下載中或已開啟的檔案會留在原處，按 <kbd>Ctrl</kbd>+<kbd>Z</kbd> 就能全部復原。

![依檔案類型整理資料夾](../capturas/organizar.png)

**暫存架**（<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>，或把檔案拖曳到上面）：收納來自不同資料夾檔案的托盤。之後可以把它們全部複製或移動到目前所在的資料夾，或一起拖曳到任何應用程式。

![放有多個資料夾檔案的暫存架](../capturas/estante.png)

**自動規則**：「只要進到下載資料夾的檔案是 PDF，就移到文件\PDF\\{año}」。每個檔案都會在下載完成後移動，無論 Lince 是開啟中或在背景執行；規則也可以改為複製而非移動、比對檔名的一部分，並套用到已經存在的檔案。每次移動都可以復原。

![自動規則](../capturas/reglas.png)

**加密保險箱**（新增 › 加密保險箱）：受密碼保護的資料夾，開啟方式和一般資料夾一樣，內部同樣可以預覽、拖放與重新命名。關閉時，其內容甚至檔名都會加密（AES-256）。Lince 進入背景時保險箱會自動關閉，從中開啟的檔案也會從暫存資料夾中清除。它是標準的 7z 檔案，因此用 7-Zip 輸入密碼也能開啟。

![開啟的保險箱內部](../capturas/boveda.png)

檔案的**舊版**（按右鍵 › 舊版）：Windows 本來就會保留的複本，來自檔案歷程記錄與磁碟區陰影複製。可以開啟其中一個版本、將它儲存在檔案旁邊，或是還原（目前的版本會移至資源回收筒）。如果 Windows 沒有保留複本，會說明如何開啟檔案歷程記錄。

![檔案的舊版](../capturas/versiones.png)

### Lince Mini

不論是在剪輯影片、在 Blender 中建模還是在寫程式，按下 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>，滑鼠旁邊就會出現一個置頂的 Lince 小視窗。輸入文字尋找檔案（或從暫存架、最近的資料夾和位置中瀏覽），再把它直接拖進你正在使用的應用程式。不必切換視窗，不必開啟完整的檔案總管，也不會打斷思緒。<kbd>Ctrl</kbd>+按一下可選取多個檔案一起拖曳，<kbd>Enter</kbd> 開啟，<kbd>Ctrl</kbd>+<kbd>Enter</kbd> 在完整的 Lince 中顯示該檔案，按 <kbd>Esc</kbd> 或按一下其他任何地方，一切都會恢復原狀。

![Lince Mini](../capturas/mini.png)

### 隨選取內容而變的動作

按右鍵（或命令列上出現的按鈕）會把適合目前選取項目的動作放在最上方，沒有子選單，也沒有用不到的選項：

- **圖片**：轉換成 PNG、JPG、WebP、BMP、TIFF 或 GIF；依百分比或最大尺寸調整大小；壓縮成 JPG；編輯標題、作者、標籤、註解和分級；在不重新壓縮的情況下移除相機、GPS 等中繼資料；並排比較兩張圖片。一律會在原始檔案旁邊建立新檔案，按 <kbd>Ctrl</kbd>+<kbd>Z</kbd> 即可移除。
- **壓縮檔**：查看內容、解壓縮到這裡（不多建資料夾）、解壓縮到資料夾，以及檢查是否有損壞。
- **程式碼專案**（Rust、Node.js、Python、.NET、Go、Unity…或任何 Git 存放庫）：開啟終端機、在 VS Code、Cursor、VSCodium 或 Zed 中開啟資料夾、查看 Git 狀態（分支、已變更的檔案、最後一次提交）以及以顏色標示的變更。

![命令列上的圖片動作](../capturas/acciones-imagen.png)

![一次調整三張相片的大小](../capturas/redimensionar.png)

![壓縮檔動作](../capturas/acciones-zip.png)

![專案的 Git 變更](../capturas/git.png)

### 你的資料夾，由你作主

**自訂資料夾**（在資料夾上按右鍵）：顏色、徽章（圖片、音樂、程式碼、Git、Blender、鎖頭…）、以你自己的圖片作為圖示，以及開啟時作為背景的顏色或圖片。這些設定由 Lince 自行保存，所以在任何磁碟機上都能使用，不會更動資料夾本身或它的 `desktop.ini`，重新命名資料夾後也會跟著走。

![擁有專屬顏色與徽章的資料夾](../capturas/identidad.png)

![自訂資料夾](../capturas/personalizar.png)

![有專屬背景的資料夾](../capturas/fondo.png)

### 所有命令與快速鍵

**命令選擇區**（<kbd>Ctrl</kbd>+<kbd>P</kbd>）：輸入你想做的事即可。

![命令選擇區](../capturas/paleta.png)

**設定**：外觀、視窗按鈕位於右側或左側、檔案圖示、預設檢視、搜尋、手機與 Windows 整合。

![設定](../capturas/ajustes.png)

**所有鍵盤快速鍵皆可變更**，一個命令也能設定多個快速鍵。

![鍵盤快速鍵](../capturas/atajos.png)

### 深色模式

![深色模式](../capturas/oscuro.png)

### 此外

- **復原與取消復原**（<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>），適用於複製、移動、重新命名、刪除、新增資料夾與壓縮檔。
- **複製佇列**，可暫停、顯示速度並處理衝突。
- **分頁**可釘選、重新命名與調整順序，也能用滑鼠側鍵上一頁與下一頁。
- **網路**：顯示網路上的電腦與共用資料夾，或連線到 `\\server`（<kbd>Ctrl</kbd>+<kbd>K</kbd>）。
- **完整的 Windows 右鍵選單**（7-Zip、Git、防毒軟體、「傳送到」…），並可與任何其他應用程式互相拖放。
- **Windows 整合**（選用）：右鍵選單中的「在 Lince 中開啟」、<kbd>Win</kbd>+<kbd>E</kbd>，以及以 Lince Explorer 開啟所有資料夾。只會修改 `HKEY_CURRENT_USER`，並可在設定中還原。
- **隨時待命**：關閉視窗後會隱藏起來，只佔用極少記憶體，因此再次開啟幾乎是瞬間完成。
- **螢幕閱讀程式**（朗讀程式、NVDA）可讀取介面。

## 有多快

在同一台電腦上測量（Ryzen、NVMe SSD、NVIDIA GT 1030、Windows 11），比較對象為 Windows 內建引擎。

| 工作 | Lince Explorer | Windows 內建引擎 |
|---|--:|--:|
| 開啟含 100,000 個檔案的資料夾，應用程式在背景執行 | **112 ms** | |
| 開啟含 100,000 個檔案的資料夾，冷啟動 | **179 ms** | |
| 複製分散於 100 個資料夾的 10,000 個 4 KB 檔案 | **2.4 s** | 30 s |
| 將分散於 100 個資料夾的 20,000 個檔案移至資源回收筒 | **9–13 ms** | 3.2 s |
| 依名稱搜尋含 230 萬個項目的磁碟機 | **24 ms** | |
| 開啟含 100,000 個檔案的資料夾時的記憶體用量 | **33 MB** | |
| 隱藏於背景時的記憶體用量 | **5–18 MB** | |

<details>
<summary><b>所有測量數據及測量方式</b></summary>

#### 開啟資料夾

從啟動應用程式到資料夾清單靜止不動所花的時間：每 25 ms 以
`PrintWindow` 擷取一次視窗，「就緒」是指連續 500 ms 沒有變化之前的最後一次變化。暖機後取三次執行的中位數。
視窗 / 就緒 / 記憶體（工作管理員中的數值）。冷啟動時不會載入磁碟機索引。

| 冷啟動 | Lince Explorer |
|---|---|
| 空資料夾 | 124 ms / **151 ms** / **21 MB** |
| 1,000 個檔案 | 120 ms / **154 ms** / **26 MB** |
| 10,000 個檔案 | 123 ms / **162 ms** / **26 MB** |
| 100,000 個檔案 | 123 ms / **179 ms** / **33 MB** |

| 應用程式已在背景執行 | Lince Explorer |
|---|---|
| 空資料夾 | 90 ms / **103 ms** / **5 MB** |
| 1,000 個檔案 | 94 ms / **107 ms** / **7 MB** |
| 10,000 個檔案 | 90 ms / **105 ms** / **8 MB** |
| 100,000 個檔案 | 98 ms / **112 ms** / **18 MB** |

#### 複製與刪除

- 分散於 100 個資料夾的 10,000 個 4 KB 檔案，交替執行 8 輪，取中位數：Lince Explorer 2.42 s，Windows 複製引擎
  （檔案總管所用的引擎）29–31 s。小檔案在 SSD 上一次同時複製 16 個，在傳統硬碟上一次 1 個，在網路磁碟機上一次 4 個。
- 將分散於 100 個資料夾的 20,000 個檔案移至資源回收筒：9–13 ms，Windows 引擎 3.2 s。檔案會以與 Windows 相同的格式移入磁碟機的
  `$Recycle.Bin`，因此桌面上的資源回收筒能看到並還原這些檔案。

#### 搜尋

- 使用索引依名稱搜尋整個 D: 磁碟機（229 萬個項目）：24 ms。在 C: 的某個資料夾下：8 ms。
- 在整台電腦上搜尋 `fecha:hoy`（今天），依據三個磁碟機的 NTFS 變更日誌：2 s 內找到 4,494 筆結果。
- 直接從 NTFS 主檔案表（MFT）建立索引：USB 硬碟上的 157 萬個項目，耗時 137 s。

#### 為什麼這麼快

- 自有的 Direct3D 11 視窗：第一個畫面由 WARP（Windows 的 CPU 繪製器，約 10 ms）繪製，同時顯示卡在另一個執行緒中啟動，
  約一秒後由顯示卡接手，畫面上完全看不出變化。
- 圖示與檔案類型會快取在磁碟上，因此第一個畫面就已完整。
- 以 `GetFileInformationByHandleEx` 列出資料夾（100,000 個檔案約 28 ms），且任何磁碟工作都不會在視窗執行緒上執行。
- 在背景執行時，你開啟的資料夾會在視窗仍隱藏時就先列出，顯示時已經繪製完成。

</details>

## 鍵盤

<details>
<summary><b>顯示所有快速鍵</b></summary>

所有快速鍵都可以在 設定 › 快速鍵 中變更。

| 按鍵 | 功能 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> | 命令選擇區 |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Lince Mini，可在任何應用程式中使用 |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | 搜尋 / 進階搜尋 |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | 前往資料夾 |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | 新增分頁 / 關閉分頁 |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | 圖示、清單、欄位、圖庫 |
| <kbd>Space</kbd> | 快速查看 |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | 雙窗格 / 切換側邊 |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | 比較 / 同步兩側 |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | 複製 / 移動到另一側 |
| <kbd>F2</kbd> | 重新命名（選取多個時：批次重新命名） |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | 移至資源回收筒 / 永久刪除 |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | 復原 / 取消復原 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | 資料夾大小 / 磁碟使用量地圖 |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | 顯示隱藏的項目 |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | 設定 |

</details>

## 安裝

**安裝程式**：下載 [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe)（Windows on ARM 請下載
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe)）並執行。它只會為目前使用者安裝，因此不需要系統管理員權限（也可以改選「所有使用者」），
會將 Lince Explorer 加入「開始」功能表，並讓你選擇 Windows 整合：右鍵選單中的「Open in Lince」、Win+E，以及預設以它開啟資料夾。
可以像其他應用程式一樣在 **設定 → 應用程式** 中解除安裝。

**可攜式**：下載[可攜式 zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
（[ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)），解壓縮到任何位置並開啟 `lince.exe`。

需要 Windows 10 或 11。設定儲存在 `%APPDATA%\Lince`，搜尋索引與快取儲存在 `%LOCALAPPDATA%\Lince`。

Lince Explorer 僅支援 Windows：它建立在 Direct3D 11、Windows Shell、NTFS 日誌與主檔案表、Media Foundation
以及資源回收筒之上。

<a id="build-from-source"></a>

### 從原始碼建置

需要 [Rust](https://rustup.rs) 1.100 或更新版本，以及 Visual Studio C++ 建置工具（Rust 的 MSVC 工具鏈需要用它們進行連結）。

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

若要建置安裝程式，請安裝 [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 或更新版本，然後執行
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss`（輸出至 `dist\`）。

推送 `v0.2.0` 這類標籤後，[GitHub Actions](../../.github/workflows/release.yml) 會執行測試、建置 x64 與 ARM64 版本，
並將安裝程式與可攜式 zip 附加到發行版本。

<details>
<summary><b>專案結構</b></summary>

| 資料夾 | 內容 |
|---|---|
| `src/gfx` | 視窗：winit、egui-winit 與 Direct3D 11 繪製器 |
| `src/app` | 你看到的一切：分頁、檢視、預覽、命令選擇區、設定、雙窗格、同步、重複檔案 |
| `src/search` | 磁碟機索引、NTFS 日誌，以及逐一走訪磁碟的搜尋 |
| `src/archive` | ZIP、7z、RAR、tar 與 ISO：列出、讀取、解壓縮、編輯 |
| `src/win` | 所有與 Windows 溝通的部分：列出檔案、圖示、Shell 選單、資源回收筒、影片、PDF、字型、3D |
| `src/core` | 附測試的純邏輯：自然排序、查詢、格式、逐行差異 |
| `vendor/egui-winit` | 修正了一行程式碼的 egui-winit，讓 AltGr 可以輸入文字 |

更多細節（西班牙文）：[功能](../../docs/FUNCIONES.md)、[架構](../../docs/ARQUITECTURA.md)、[效能](../../docs/RENDIMIENTO.md)。

</details>

## 參與貢獻

歡迎回報錯誤、提出想法與發送 pull request：請參閱 [CONTRIBUTING.md](../../CONTRIBUTING.md)。安全性問題請依照
[SECURITY.md](../../SECURITY.md) 的說明私下回報。

## 致謝

- [egui](https://github.com/emilk/egui)、[winit](https://github.com/rust-windowing/winit)、[windows-rs](https://github.com/microsoft/windows-rs)、
  [zip](https://crates.io/crates/zip)、[sevenz-rust2](https://crates.io/crates/sevenz-rust2)、[rayon](https://crates.io/crates/rayon)
  以及 `Cargo.toml` 中的其他 crate。
- RAR 壓縮檔透過 [rarchive](https://crates.io/crates/rarchive)（MIT）讀取，這是一個以 Rust 撰寫的 RAR 讀取器。
- 檔案類型圖示來自 [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme)（MIT）。

## 授權

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies。Lince Explorer 的名稱、標誌與圖示位於 `docs/marca/` 與 `assets/`。
