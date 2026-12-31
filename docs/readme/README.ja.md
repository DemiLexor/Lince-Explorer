<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <b>日本語</b> ·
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

<img alt="Lince Explorer：Rust で書かれた Windows 用のオープンソースのファイルエクスプローラー" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>ディスクを待たない、Windows 用ファイルエクスプローラー。</b><br>
  瞬時の検索、タブ、デュアルペイン、フォルダーのように開けるアーカイブ、そして <kbd>Space</kbd> でプレビュー。<br>
  見た目は macOS の Finder 風。Rust でゼロから開発。オープンソース。
</p>

<p align="center"><sub>開発: <b>CloudBird Technologies</b> · 作者: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.11 s</h3>100,000 ファイルのフォルダーを開く時間<br><sub>コールドスタートからは 0.18 s</sub></td>
    <td align="center" width="25%"><h3>12×</h3>小さなファイル 10,000 個のコピーが高速に<br><sub>2.4 s、Windows 標準エンジン：30 s</sub></td>
    <td align="center" width="25%"><h3>0.01 s</h3>20,000 ファイルをごみ箱へ送る時間<br><sub>Windows 標準エンジン：3.2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>230 万ファイルを名前で検索<br><sub>ドライブの独自インデックスを使用</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="最新バージョン" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="ダウンロード数" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 と 11、x64 と ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Rust で開発" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT ライセンス" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Windows 版をダウンロード（x64）" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Windows on ARM 版をダウンロード（ARM64）" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="ソースからビルド" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Windows 10 / 11 用のインストーラーで、管理者権限は不要です。インストールしたくない場合は<a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">ポータブル版 zip</a>をどうぞ。</sub>
</p>

> [!NOTE]
> **現在、インターフェースはスペイン語のみです。** アプリ本体の翻訳は予定しています。このページは 23 言語で読めます。
> アプリはまだコード署名されていないため、初回起動時に Windows SmartScreen が「Windows によって PC が保護されました」と表示することがあります。その場合は
> **詳細情報** をクリックし、**実行** をクリックしてください。

## 0.1.0 の新機能

最初の公開リリースです：

- **瞬時の検索**：独自のファイル名インデックスでドライブ全体を検索。インデックスは NTFS 変更ジャーナルで常に最新に保たれます。フィルター（`tipo:imagen`、`tamaño:>100mb`、`fecha:7d`、`contiene:"text"`、`re:` 正規表現）と保存した検索にも対応。
- **4 つの表示**：サムネイル付きアイコン、リスト、カラム、ギャラリー。タブ、サイドバー、カラータグ、ライト／ダークモードも備えています。
- サイドパネルでの**プレビュー**と、<kbd>Space</kbd> でのクイックルック：画像、音声付きの動画とオーディオ、PDF、Word、Excel、PowerPoint、**シンタックスハイライト付きのコード**、インストール不要の**フォント**、マウスの動きに合わせて回る **3D モデル**（STL と OBJ）。
- **アーカイブをフォルダーとして**：ZIP、7z、RAR、tar、ISO。ZIP、7z、tar は中身を直接編集でき、AES-256 パスワード付きの ZIP や 7z も作成できます。
- **デュアルペイン**で 2 つのフォルダーを比較し、**ワンステップで同期**（片方向、逆方向、双方向、ミラー）。
- 一時停止・速度表示・競合処理に対応した**コピーキュー**と、ほぼすべての操作の**元に戻す**（<kbd>Ctrl</kbd>+<kbd>Z</kbd>）。
- **重複ファイル検索**、**ディスク使用量マップ**、QR コードを使ったローカルネットワーク経由での**スマートフォンとのファイル送受信**。
- **すべてのキーボードショートカットを変更可能**。スクリーンリーダー（ナレーター、NVDA）でインターフェースを読み上げられます。

全リストは [CHANGELOG.md](../../CHANGELOG.md) にあります。

## スクリーンショット

| | |
|---|---|
| ![プレビュー付きリスト](../../docs/capturas/principal.png) プレビューペイン付きの**リスト** | ![サムネイル付きアイコン](../../docs/capturas/iconos.png) サムネイル付きの**アイコン** |
| ![ギャラリー](../../docs/capturas/galeria.png) **ギャラリー**：大きなプレビューとサムネイルの帯 | ![カラム](../../docs/capturas/columnas.png) Finder と同じ**カラム** |
| ![ダークモードとコード](../../docs/capturas/oscuro-codigo.png) **ダークモード**と色付きのコード | ![クイックルック](../../docs/capturas/vista-rapida-codigo.png) <kbd>Space</kbd> で**クイックルック** |
| ![3D モデル](../../docs/capturas/modelo-3d.png) マウスで回る **3D モデル** | ![動画](../../docs/capturas/video.png) マウスを動かしてシークできる**動画** |
| ![比較](../../docs/capturas/comparar.png) 2 つのフォルダーを比較する**デュアルペイン** | ![同期](../../docs/capturas/sincronizar.png) ワンステップで**同期** |
| ![重複ファイル](../../docs/capturas/duplicados.png) 名前・サイズ・内容による**重複ファイル**検索 | ![ディスクマップ](../../docs/capturas/mapa.png) **ディスク使用量マップ** |
| ![コマンドパレット](../../docs/capturas/paleta.png) **コマンドパレット**（<kbd>Ctrl</kbd>+<kbd>P</kbd>） | ![ショートカット](../../docs/capturas/atajos.png) **カスタマイズ可能なショートカット** |

## どれくらい速いか

1 台の PC（Ryzen、NVMe SSD、NVIDIA GT 1030、Windows 11）で、Windows 標準エンジンと比較して測定しました。

| 処理 | Lince Explorer | Windows 標準エンジン |
|---|--:|--:|
| 100,000 ファイルのフォルダーを開く（アプリはバックグラウンドで常駐） | **112 ms** | |
| 100,000 ファイルのフォルダーを開く（コールドスタート） | **179 ms** | |
| 100 フォルダーに分かれた 4 KB のファイル 10,000 個をコピー | **2.4 s** | 30 s |
| 100 フォルダーに分かれた 20,000 ファイルをごみ箱へ送る | **9–13 ms** | 3.2 s |
| 230 万エントリのドライブを名前で検索 | **24 ms** | |
| 100,000 ファイルのフォルダーを開いた状態のメモリ | **33 MB** | |
| バックグラウンドで非表示のときのメモリ | **5–18 MB** | |

<details>
<summary><b>すべての測定結果と測定方法</b></summary>

#### フォルダーを開く

アプリの起動からフォルダーの一覧が静止するまでの時間です。25 ms ごとに
`PrintWindow` でウィンドウをキャプチャし、変化のない状態が 500 ms 続く直前の最後の変化を「準備完了」とします。ウォームアップ後の 3 回の中央値です。
ウィンドウ / 準備完了 / メモリ（タスクマネージャーの値）。コールドスタート時にはドライブのインデックスを読み込みません。

| コールドスタート | Lince Explorer |
|---|---|
| 空のフォルダー | 124 ms / **151 ms** / **21 MB** |
| 1,000 ファイル | 120 ms / **154 ms** / **26 MB** |
| 10,000 ファイル | 123 ms / **162 ms** / **26 MB** |
| 100,000 ファイル | 123 ms / **179 ms** / **33 MB** |

| アプリがバックグラウンドで常駐中 | Lince Explorer |
|---|---|
| 空のフォルダー | 90 ms / **103 ms** / **5 MB** |
| 1,000 ファイル | 94 ms / **107 ms** / **7 MB** |
| 10,000 ファイル | 90 ms / **105 ms** / **8 MB** |
| 100,000 ファイル | 98 ms / **112 ms** / **18 MB** |

#### コピーと削除

- 100 フォルダーに分かれた 4 KB のファイル 10,000 個、交互に 8 回実行した中央値：Lince Explorer 2.42 s、Windows のコピーエンジン
  （エクスプローラーが使うもの）29–31 s。小さなファイルは SSD では 16 個ずつ、回転式ディスクでは 1 個ずつ、ネットワークドライブでは 4 個ずつ同時にコピーします。
- 100 フォルダーに分かれた 20,000 ファイルをごみ箱へ：9–13 ms、Windows のエンジン 3.2 s。ファイルは Windows と同じ形式でドライブの
  `$Recycle.Bin` に移動されるため、デスクトップのごみ箱から確認・復元できます。

#### 検索

- インデックスを使い、D: ドライブ全体（229 万エントリ）を名前で検索：24 ms。C: の 1 つのフォルダー以下：8 ms。
- PC 全体を対象に `fecha:hoy`（今日）を検索、3 つのドライブの NTFS 変更ジャーナルから：2 s で 4,494 件。
- NTFS のマスターファイルテーブルから直接インデックスを作成：USB ハードディスク上の 157 万エントリで 137 s。

#### なぜこんなに速いのか

- 独自の Direct3D 11 ウィンドウ：最初のフレームは WARP（Windows の CPU レンダラー、約 10 ms）で描画し、その間に別スレッドでグラフィックカードを起動。
  約 1 秒後にカードへ切り替わりますが、画面上は何も変わりません。
- アイコンとファイルの種類はディスクにキャッシュされるので、最初のフレームから完全な状態で表示されます。
- フォルダーの一覧は `GetFileInformationByHandleEx` で取得し（100,000 ファイルで約 28 ms）、ディスク処理がウィンドウのスレッドで動くことは一切ありません。
- バックグラウンド常駐時は、開いたフォルダーをウィンドウが非表示のうちに読み込み、描画済みの状態で表示します。

</details>

## できること

- **ブラウズ。** ピン留め・名前変更・並べ替えができるタブ、マウスのサイドボタンで戻る／進む、デュアルペイン、アイコン、リスト、カラム、
  ギャラリー、プレビューペイン、カラータグ、「PC」、ごみ箱、ネットワーク共有。
- **検索。** ドライブのファイル名インデックス（Everything のような）を NTFS ジャーナルで常に最新に保ち、種類、サイズ、
  日付、パス、内容、正規表現でのフィルター、そしてサイドバーに保存した検索。
- **ファイル。** 元に戻す／やり直し、プレビュー付きの一括名前変更、必要なときだけのフォルダーサイズ計算、Windows の完全なコンテキストメニュー、
  ほかのあらゆるアプリとのドラッグ＆ドロップ、一時停止と競合処理に対応したコピーキュー。
- **アーカイブ。** ZIP、7z、RAR、tar、ISO をフォルダーのように開けます。ZIP、7z、tar は中身を直接編集できます。
- **ツール。** 2 つのフォルダーの比較と同期、重複ファイル検索、ディスク使用量マップ、Wi-Fi 経由でのスマートフォンとのファイル送受信。
- **Windows 連携。** オプションで、コンテキストメニューの「Lince で開く」、<kbd>Win</kbd>+<kbd>E</kbd>、すべてのフォルダーを Lince
  Explorer で開く設定。変更するのは `HKEY_CURRENT_USER` だけで、設定から元に戻せます。
- **バックグラウンド。** ウィンドウを閉じてもごくわずかなメモリで非表示のまま残るため、次はほぼ一瞬で開きます。

<details>
<summary><b>キーボード</b></summary>

すべてのショートカットは 設定 › ショートカット で変更できます。

| キー | 動作 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> または <kbd>F1</kbd> | コマンドパレット（どのアプリからでも <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>） |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | 検索 / 詳細検索 |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | フォルダーへ移動 |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | 新しいタブ / タブを閉じる |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | アイコン、リスト、カラム、ギャラリー |
| <kbd>Space</kbd> | クイックルック |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | デュアルペイン / 左右の切り替え |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | 両側を比較 / 同期 |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | 反対側へコピー / 移動 |
| <kbd>F2</kbd> | 名前の変更（複数選択時：一括名前変更） |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | ごみ箱へ / 完全に削除 |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | 元に戻す / やり直し |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | フォルダーサイズ / ディスク使用量マップ |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | 隠しファイルを表示 |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | 設定 |

</details>

## インストール

**インストーラー**：[Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe)（Windows on ARM の場合は
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe)）をダウンロードして実行します。現在のユーザーだけにインストールされるため、管理者権限は求められません（「すべてのユーザー」を選ぶこともできます）。
Lince Explorer がスタートメニューに追加され、Windows 連携（右クリックメニューの「Open in Lince」、Win+E、フォルダーを既定で Lince で開く）を選べます。
ほかのアプリと同じく **設定 → アプリ** からアンインストールできます。

**ポータブル版**：[ポータブル版 zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
（[ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)）をダウンロードし、好きな場所に展開して `lince.exe` を開きます。

Windows 10 または 11 が必要です。設定は `%APPDATA%\Lince` に、検索インデックスとキャッシュは `%LOCALAPPDATA%\Lince` に保存されます。

Lince Explorer は Windows 専用です。Direct3D 11、Windows シェル、NTFS ジャーナルとマスターファイルテーブル、Media Foundation、
ごみ箱の上に作られています。

<a id="build-from-source"></a>

### ソースからビルド

[Rust](https://rustup.rs) 1.100 以降と、Visual Studio C++ ビルドツール（Rust の MSVC ツールチェーンがリンクに使用します）が必要です。

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

インストーラーをビルドするには、[Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 以降をインストールして
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` を実行します（出力先は `dist\`）。

`v0.2.0` のようなタグをプッシュすると、[GitHub Actions](../../.github/workflows/release.yml) がテストを実行し、x64 版と ARM64 版をビルドして、
インストーラーとポータブル版 zip をリリースに添付します。

<details>
<summary><b>プロジェクト構成</b></summary>

| フォルダー | 中身 |
|---|---|
| `src/gfx` | ウィンドウ：winit、egui-winit、Direct3D 11 レンダラー |
| `src/app` | 目に見えるものすべて：タブ、表示、プレビュー、パレット、設定、デュアルペイン、同期、重複ファイル |
| `src/search` | ドライブのインデックス、NTFS ジャーナル、ディスクを走査する検索 |
| `src/archive` | ZIP、7z、RAR、tar、ISO：一覧、読み込み、展開、編集 |
| `src/win` | Windows とやり取りするものすべて：一覧、アイコン、シェルメニュー、ごみ箱、動画、PDF、フォント、3D |
| `src/core` | テスト付きの純粋なロジック：自然順ソート、クエリ、フォーマット、行単位の差分 |
| `vendor/egui-winit` | AltGr で文字を入力できるよう 1 行だけ修正した egui-winit |

さらに詳しく（スペイン語）：[機能](../../docs/FUNCIONES.md)、[アーキテクチャ](../../docs/ARQUITECTURA.md)、[パフォーマンス](../../docs/RENDIMIENTO.md)。

</details>

## コントリビュート

バグ報告、アイデア、プルリクエストを歓迎します。[CONTRIBUTING.md](../../CONTRIBUTING.md) をご覧ください。セキュリティ上の問題は
[SECURITY.md](../../SECURITY.md) の説明に従って非公開で報告してください。

## 謝辞

- [egui](https://github.com/emilk/egui)、[winit](https://github.com/rust-windowing/winit)、[windows-rs](https://github.com/microsoft/windows-rs)、
  [zip](https://crates.io/crates/zip)、[sevenz-rust2](https://crates.io/crates/sevenz-rust2)、[rayon](https://crates.io/crates/rayon)、
  そして `Cargo.toml` にあるその他のクレート。
- RAR アーカイブは、Rust で書かれた RAR リーダー [rarchive](https://crates.io/crates/rarchive)（MIT）で読み込んでいます。
- ファイルの種類のアイコンは [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme)（MIT）のものです。

## ライセンス

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies。Lince Explorer の名前、ロゴ、アイコンは `docs/marca/` と `assets/` にあります。
