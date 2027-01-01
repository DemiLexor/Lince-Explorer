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

## 0.1.13 の新機能

- **Lince Mini**：どのアプリでも <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> を押してファイルを探し、そのまま Premiere、Blender、コードエディターにドラッグできます。
- **選んだものに合わせたアクション**：画像（変換、サイズ変更、圧縮、メタデータ、比較）、アーカイブ（中身を見る、ここに展開、検査）、コードプロジェクト（ターミナル、エディター、Git の状態と変更）。
- **フォルダーの個性**：フォルダーに専用の色、バッジ、アイコン、背景を設定できます。

全リストは [CHANGELOG.md](../../CHANGELOG.md) にあります。

## 機能

### Windows 11 のような見た目と使い心地

タブはいちばん上に並び、ツールバーはウィンドウの幅いっぱいに広がり、サイドバーにはお気に入り、ドライブ（使用量を示すバー付き）、ネットワーク、カラータグがまとまっています。ライトモード、ダークモード、または Windows の設定に合わせることもできます。

**アドレスバー。** フォルダー名をクリック（または <kbd>Ctrl</kbd>+<kbd>L</kbd> を押す）してパスを入力します。最近使ったフォルダーが一覧で表示され、入力に合わせて一致するサブフォルダーを提案します。<kbd>↑</kbd>/<kbd>↓</kbd> で選び、<kbd>Tab</kbd> で補完し、<kbd>Enter</kbd> で移動します。`%VARIABLES%`、ネットワークパス、`cmd` や `code .` のようなコマンドも使えます。

![最近使ったフォルダーと候補が表示されたアドレスバー](../capturas/barra-direcciones.png)

**コマンドバー。** 新しいフォルダーやテキストドキュメントの作成、切り取り、コピー、貼り付け、名前の変更、共有、削除に加え、**並べ替え**と**表示**のメニューがあります。Windows と同じく、選択したものに応じて専用の操作が加わります。画像なら*デスクトップの背景に設定*や*左に回転／右に回転*、アーカイブなら*すべて展開*です。

![並べ替えメニューを開いたコマンドバー](../capturas/barra-comandos.png)

### フォルダーの 4 つの表示方法

**リスト**：並べ替えやサイズ変更ができる列と、右側の詳細ペイン。

![詳細ペイン付きのリスト表示](../capturas/principal.png)

**アイコン**：写真、動画、PDF、Office ドキュメント、3D モデルの本物のサムネイル付き。各ファイルはいつものアイコンやサムネイルのままで、隅の小さなバッジで種類がひと目でわかります（1,100 以上の拡張子に対応、Material Icon Theme のスタイル）。

![サムネイルとファイルの種類バッジ付きのアイコン](../capturas/iconos.png)

**Windows と同じアイコンサイズ**：表示メニューから特大、大、中、小を選べます。<kbd>Ctrl</kbd> + マウスホイールやステータスバーのスライダーを使えば、その間のどんなサイズにもできます。

![特大アイコンと表示メニュー](../capturas/tamanos-iconos.png)

**カラム**：macOS の Finder と同じく、各フォルダーが次の列に開き、最後の列でファイルをプレビューします。

![JSON のプレビューを表示したカラム表示](../capturas/columnas.png)

**ギャラリー**：上に大きなプレビュー、下にサムネイルの帯。<kbd>←</kbd> と <kbd>→</kbd> で写真を順に見られます。

![ギャラリー表示](../capturas/galeria.png)

### ほぼ何でもプレビュー、ほかのアプリは不要

詳細ペインにファイルが表示され、<kbd>Space</kbd> で大きく開きます（Quick Look）。ほかのプログラムをインストールする必要はありません。

**3D モデル**（glTF/GLB、FBX、3MF、STL、OBJ）はマウスを動かすと回転します。Bambu Studio、PrusaSlicer、Cura の 3MF ファイルは、ファイルに含まれる画像を表示します。

![詳細ペインの 3D モデル](../capturas/modelo-3d.png)

**PDF** は全ページを表示でき、Word、Excel、PowerPoint にも対応しています。

![詳細ペインの PDF](../capturas/pdf.png)

**動画と音声**は音付きで再生されます。アイコン表示では、動画の上でマウスを動かすと YouTube のように中身をシークできます。

![詳細ペインの動画](../capturas/video.png)

**シンタックスハイライト付きのコード**（約 30 言語）とテキストを、ペインでも <kbd>Space</kbd> でも表示できます。

![JavaScript ファイルのクイックルック](../capturas/vista-rapida-codigo.png)

**フォント**はインストールせずに、名前と作者と一緒に表示できます。

![フォントのプレビュー](../capturas/fuente.png)

### アーカイブはフォルダーのように開く

ZIP、RAR、7z、tar（.tar.gz、.tar.xz、.tar.bz2）、ISO はダブルクリックで開き、普通のフォルダーと同じように中を見られます。中のファイルもサムネイルとプレビュー付きです。ZIP、7z、tar は中身を直接変更できます：貼り付け、名前の変更、削除、フォルダーの追加。パスワード付きのアーカイブは一度だけパスワードを尋ねます。

![サムネイル付きで表示した ZIP の中身](../capturas/zip.png)

RAR は Rust で書かれたリーダーで読み込むので、WinRAR は不要です。

![コードをプレビューした RAR の中身](../capturas/rar.png)

ZIP または 7z に**圧縮**でき、必要なら AES-256 のパスワードも付けられます。

![3 枚の写真を圧縮](../capturas/comprimir.png)

### 検索

ドライブ全体を対象にした**瞬時の検索**：Lince はファイル名の独自インデックスを持ち（Everything のように）、NTFS 変更ジャーナルで更新します。このフォルダー、そのサブフォルダー、またはすべての場所を検索できます。

![検索結果](../capturas/buscar.png)

**詳細検索**は検索ボックスのフィルターボタン（または <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>）から：種類、サイズ、日付、パス、ファイル内のテキスト、正規表現を、クリックするチップでも入力する言葉（`tipo:imagen tamaño:>60kb`）でも指定できます。検索を保存すると、サイドバーに残ります。

![フィルター付きの詳細検索](../capturas/busqueda-avanzada.png)

### ツール

すべて**ツール**メニュー（レンチのアイコン）からワンクリックで使え、それぞれに何をするかの説明が 1 行付いています。

![ツールメニュー](../capturas/herramientas.png)

**デュアルペインと比較。** 2 つのフォルダーを並べて表示し（<kbd>Ctrl</kbd>+<kbd>D</kbd>）、その間でコピーや移動ができます。*比較*は、片側にしかないものや異なるものに印を付けます。

![2 つのフォルダーの比較](../capturas/comparar.png)

**ワンステップで同期**：左から右、右から左、双方向、ミラー。実行前に何がコピーされるかを表示します。

![2 つのフォルダーの同期](../capturas/sincronizar.png)

**重複ファイル検索**：名前、サイズ、内容が同じファイルを、取り戻せる容量ごとにグループ化します。最も古いコピーか最も新しいコピーを残し、残りはごみ箱へ送れます。

![重複ファイル](../capturas/duplicados.png)

**ディスク使用量マップ**：占める容量に比例した大きさの長方形を種類ごとに色分けし、凡例付きで表示します。フォルダーをクリックすると中に入れます。

![ディスク使用量マップ](../capturas/mapa.png)

**フォルダーサイズ**を必要なときだけリストに表示（<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>）。

![リストに表示したフォルダーサイズ](../capturas/tamanos-carpetas.png)

**Wi-Fi でスマートフォンと。** スマートフォンで QR コードを読み取って写真や動画を PC に送ったり、PC 上のファイルを選んでスマートフォンにダウンロードしたりできます。インターネットは経由せず、スマートフォンにアプリも必要ありません。

![スマートフォンからファイルを受信](../capturas/telefono.png)

**カラータグ**はどのファイルやフォルダーにも付けられ、サイドバーに一覧表示されるので、タグごとにすべてのファイルを確認できます。

![カラータグ](../capturas/etiquetas.png)

**一括名前変更**（複数のファイルを選択して <kbd>F2</kbd>）：検索と置換、前後への追加、連番。新しい名前はすべてプレビューで確認できます。

![一括名前変更](../capturas/renombrar.png)

### 整理と保護

**整理**（コマンドバーの並べ替えと表示の隣）：ファイルの種類ごとにフォルダーを 1 つずつ作り、ばらばらのファイルをそこへ移動します。拡張子別（`pdf`、`html`、`jpg`…）または種類別（画像、ドキュメント、ビデオ、コード、3D モデル…）を選べます。何かが移動する前にすべてのフォルダーを確認でき、ダウンロード中や開いているファイルはそのまま残り、<kbd>Ctrl</kbd>+<kbd>Z</kbd> ですべて元に戻せます。

![フォルダーをファイルの種類別に整理](../capturas/organizar.png)

**シェルフ**（<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>、またはファイルをドラッグして載せる）：別々のフォルダーのファイルを置いておけるトレイです。そのあと、いま開いているフォルダーにまとめてコピーまたは移動したり、まとめて任意のアプリにドラッグしたりできます。

![複数のフォルダーのファイルを載せたシェルフ](../capturas/estante.png)

**自動ルール**：「ダウンロードに届いたものが PDF なら、ドキュメント\PDF\\{año} へ」。各ファイルはダウンロードが終わった時点で移動されます。Lince を開いているときも、バックグラウンドにあるときも同じです。ルールでは移動の代わりにコピーしたり、名前の一部で一致させたり、すでにあるファイルに適用したりもできます。どの移動も元に戻せます。

![自動ルール](../capturas/reglas.png)

**暗号化された保管庫**（新規作成 › 暗号化された保管庫）：パスワードで保護されたフォルダーで、ほかのフォルダーと同じように開き、中でもプレビュー、ドラッグ＆ドロップ、名前の変更が使えます。閉じているあいだは、中身はもちろんファイル名まで暗号化されます（AES-256）。Lince がバックグラウンドに回ると自動的に閉じ、保管庫から開いたファイルは一時フォルダーから消去されます。標準の 7z ファイルなので、パスワードがあれば 7-Zip でも開けます。

![開いた保管庫の中](../capturas/boveda.png)

ファイルの**以前のバージョン**（右クリック › 以前のバージョン）：Windows がすでに保存しているコピーを、ファイル履歴とボリューム シャドウ コピーから表示します。開く、元のファイルの隣に保存する、復元する（現在のものはごみ箱へ）のいずれかを選べます。Windows がコピーを保存していない場合は、ファイル履歴を有効にする方法を案内します。

![ファイルの以前のバージョン](../capturas/versiones.png)

### Lince Mini

動画の編集中、Blender でのモデリング中、コードを書いている最中に <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> を押すと、マウスのすぐ隣に小さな Lince のウィンドウがすべての上に表示されます。入力してファイルを探し（またはシェルフ、最近のフォルダー、場所から参照し）、使っていたアプリにそのままドラッグします。ウィンドウを切り替える必要も、エクスプローラー全体を開く必要もなく、作業の流れも途切れません。<kbd>Ctrl</kbd>+クリックで複数選んでまとめてドラッグ、<kbd>Enter</kbd> で開き、<kbd>Ctrl</kbd>+<kbd>Enter</kbd> でフル版の Lince にファイルを表示し、<kbd>Esc</kbd> を押すかほかの場所をクリックすれば、すべて元どおりになります。

![Lince Mini](../capturas/mini.png)

### 選んだものに合わせたアクション

右クリック（またはコマンドバーに現れるボタン）で、選択したものに合った操作が一番上に並びます。サブメニューも、関係のない項目もありません：

- **画像**：PNG、JPG、WebP、BMP、TIFF、GIF への変換、パーセントまたは最大サイズでのサイズ変更、JPG としての圧縮、タイトル・作成者・タグ・コメント・評価の編集、再圧縮せずにカメラ情報や GPS などのメタデータを削除、2 枚を並べて比較。常に元のファイルの隣に新しいファイルが作られ、<kbd>Ctrl</kbd>+<kbd>Z</kbd> で削除できます。
- **アーカイブ**：中身を見る、ここに展開（余分なフォルダーなし）、フォルダーに展開、壊れていないかの検査。
- **コードプロジェクト**（Rust、Node.js、Python、.NET、Go、Unity…、または任意の Git リポジトリ）：ターミナルを開く、VS Code、Cursor、VSCodium、Zed でフォルダーを開く、Git の状態（ブランチ、変更されたファイル、最新のコミット）と変更を色付きで表示。

![コマンドバーの画像アクション](../capturas/acciones-imagen.png)

![3 枚の写真を一度にサイズ変更](../capturas/redimensionar.png)

![アーカイブのアクション](../capturas/acciones-zip.png)

![プロジェクトの Git の変更](../capturas/git.png)

### フォルダーを自分らしく

**フォルダーのカスタマイズ**（フォルダーを右クリック）：色、バッジ（画像、音楽、コード、Git、Blender、鍵…）、アイコンにする自分の画像、開いたときの背景にする色や画像。設定は Lince 自身が保存するので、どのドライブでも使え、フォルダーやその `desktop.ini` には手を加えず、フォルダーの名前を変えても設定はついてきます。

![専用の色とバッジを付けたフォルダー](../capturas/identidad.png)

![フォルダーのカスタマイズ](../capturas/personalizar.png)

![専用の背景を持つフォルダー](../capturas/fondo.png)

### すべてのコマンドとショートカット

**コマンドパレット**（<kbd>Ctrl</kbd>+<kbd>P</kbd>）：やりたいことを入力するだけです。

![コマンドパレット](../capturas/paleta.png)

**設定**：外観、ウィンドウボタンの位置（右または左）、ファイルアイコン、既定の表示、検索、スマートフォン、Windows 連携。

![設定](../capturas/ajustes.png)

**すべてのキーボードショートカットを変更可能**で、1 つのコマンドに複数のショートカットを割り当てられます。

![キーボードショートカット](../capturas/atajos.png)

### ダークモード

![ダークモード](../capturas/oscuro.png)

### その他

- コピー、移動、名前の変更、削除、新しいフォルダー、アーカイブの**元に戻す／やり直し**（<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>）。
- 一時停止、速度表示、競合処理に対応した**コピーキュー**。
- ピン留め・名前変更・並べ替えができる**タブ**。マウスのサイドボタンで戻る／進むも可能です。
- **ネットワーク**：ネットワーク上のコンピューターと共有フォルダー、または `\\server` への接続（<kbd>Ctrl</kbd>+<kbd>K</kbd>）。
- **Windows の完全なコンテキストメニュー**（7-Zip、Git、ウイルス対策、「送る」…）と、ほかのあらゆるアプリとのドラッグ＆ドロップ。
- **Windows 連携**（オプション）：コンテキストメニューの「Lince で開く」、<kbd>Win</kbd>+<kbd>E</kbd>、すべてのフォルダーを Lince Explorer で開く設定。変更するのは `HKEY_CURRENT_USER` だけで、設定から元に戻せます。
- **いつでも準備完了**：ウィンドウを閉じてもごくわずかなメモリで非表示のまま残るため、次はほぼ一瞬で開きます。
- **スクリーンリーダー**（ナレーター、NVDA）でインターフェースを読み上げられます。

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

## キーボード

<details>
<summary><b>すべてのショートカットを表示</b></summary>

すべてのショートカットは 設定 › ショートカット で変更できます。

| キー | 動作 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> または <kbd>F1</kbd> | コマンドパレット |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | どのアプリからでも Lince Mini |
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
