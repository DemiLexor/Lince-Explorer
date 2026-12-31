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

## 0.1.0 版新功能

第一個公開版本：

- **即時搜尋**：以自建的檔名索引搜尋整個磁碟機，並透過 NTFS 變更日誌保持最新；支援篩選條件（`tipo:imagen`、`tamaño:>100mb`、`fecha:7d`、`contiene:"text"`、`re:` 規則運算式）與已儲存的搜尋。
- **四種檢視**：含縮圖的圖示、清單、欄位與圖庫，並提供分頁、側邊欄、色彩標籤，以及淺色或深色模式。
- 側邊面板**預覽**，以及按 <kbd>Space</kbd> 開啟的快速查看：圖片、有聲音的影片與音訊、PDF、Word、Excel 與 PowerPoint、**語法上色的程式碼**、無須安裝即可檢視的**字型**，以及隨滑鼠移動旋轉的 **3D 模型**（STL 與 OBJ）。
- **壓縮檔即資料夾**：ZIP、7z、RAR、tar 與 ISO。ZIP、7z 與 tar 可直接在內部編輯；可建立使用 AES-256 密碼的 ZIP 或 7z。
- **雙窗格**：比較兩個資料夾，並**一步完成同步**（單向、反向、雙向或鏡像）。
- **複製佇列**：可暫停、顯示速度並處理衝突；幾乎所有操作都能**復原**（<kbd>Ctrl</kbd>+<kbd>Z</kbd>）。
- **重複檔案搜尋**、**磁碟使用量地圖**，以及透過區域網路掃描 QR 碼**與手機互傳檔案**。
- **所有鍵盤快速鍵皆可變更**，螢幕閱讀程式（朗讀程式、NVDA）也能讀取介面。

完整清單請見 [CHANGELOG.md](../../CHANGELOG.md)。

## 螢幕截圖

| | |
|---|---|
| ![含預覽的清單](../../docs/capturas/principal.png) 含預覽窗格的**清單** | ![含縮圖的圖示](../../docs/capturas/iconos.png) 含縮圖的**圖示** |
| ![圖庫](../../docs/capturas/galeria.png) **圖庫**：大型預覽加上一排縮圖 | ![欄位](../../docs/capturas/columnas.png) **欄位**，就像 Finder |
| ![深色模式與程式碼](../../docs/capturas/oscuro-codigo.png) **深色模式**與彩色程式碼 | ![快速查看](../../docs/capturas/vista-rapida-codigo.png) 按 <kbd>Space</kbd> **快速查看** |
| ![3D 模型](../../docs/capturas/modelo-3d.png) 隨滑鼠旋轉的 **3D 模型** | ![影片](../../docs/capturas/video.png) 移動滑鼠即可拖曳進度的**影片** |
| ![比較](../../docs/capturas/comparar.png) **雙窗格**比較兩個資料夾 | ![同步](../../docs/capturas/sincronizar.png) 一步完成**同步** |
| ![重複檔案](../../docs/capturas/duplicados.png) 依名稱、大小與內容找出**重複檔案** | ![磁碟地圖](../../docs/capturas/mapa.png) **磁碟使用量地圖** |
| ![命令選擇區](../../docs/capturas/paleta.png) **命令選擇區**（<kbd>Ctrl</kbd>+<kbd>P</kbd>） | ![快速鍵](../../docs/capturas/atajos.png) **可自訂的快速鍵** |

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

## 功能

- **瀏覽。** 可釘選、重新命名與調整順序的分頁，用滑鼠側鍵上一頁與下一頁，雙窗格，圖示、清單、欄位
  與圖庫檢視，預覽窗格，色彩標籤，「本機」、資源回收筒與網路共用資料夾。
- **搜尋。** 磁碟機檔名索引（類似 Everything），透過 NTFS 日誌保持最新，可依類型、大小、
  日期、路徑、內容與規則運算式篩選，已儲存的搜尋會顯示在側邊欄。
- **檔案。** 復原與取消復原，含預覽的批次重新命名，依需求計算資料夾大小，完整的 Windows 右鍵選單，可與任何其他應用程式
  互相拖放，以及可暫停並處理衝突的複製佇列。
- **壓縮檔。** ZIP、7z、RAR、tar 與 ISO 可像資料夾一樣開啟；ZIP、7z 與 tar 可直接在內部編輯。
- **工具。** 比較並同步兩個資料夾、找出重複檔案、磁碟使用量地圖，以及透過 Wi-Fi 與手機互傳檔案。
- **Windows 整合。** 可選擇在右鍵選單加入「在 Lince 中開啟」、接管 <kbd>Win</kbd>+<kbd>E</kbd>，以及以 Lince
  Explorer 開啟所有資料夾。只會修改 `HKEY_CURRENT_USER`，並可在設定中還原。
- **背景執行。** 關閉視窗後會隱藏起來，只佔用極少記憶體，因此再次開啟幾乎是瞬間完成。

<details>
<summary><b>鍵盤</b></summary>

所有快速鍵都可以在 設定 › 快速鍵 中變更。

| 按鍵 | 功能 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> | 命令選擇區（在任何應用程式中按 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>） |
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
