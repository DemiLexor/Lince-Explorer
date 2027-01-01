<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <b>简体中文</b> ·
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

<img alt="Lince Explorer：一款用 Rust 编写的开源 Windows 文件管理器" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>一款从不等待磁盘的 Windows 文件管理器。</b><br>
  即时搜索、标签页、双窗格、像文件夹一样打开的压缩包，按 <kbd>Space</kbd> 即可预览。<br>
  外观类似 macOS 的访达（Finder）。用 Rust 从零写成。开源。
</p>

<p align="center"><sub>由 <b>CloudBird Technologies</b> 开发 · 作者 <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.11 s</h3>打开一个含 100,000 个文件的文件夹<br><sub>冷启动时为 0.18 s</sub></td>
    <td align="center" width="25%"><h3>12×</h3>复制 10,000 个小文件的速度提升<br><sub>2.4 s，Windows 自带引擎：30 s</sub></td>
    <td align="center" width="25%"><h3>0.01 s</h3>将 20,000 个文件移入回收站<br><sub>Windows 自带引擎：3.2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>按名称搜索 230 万个文件<br><sub>使用自建的驱动器索引</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="下载次数" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 和 11，x64 和 ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="用 Rust 编写" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT 许可证" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="下载 Windows 版（x64）" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="下载 Windows on ARM 版（ARM64）" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="从源码构建" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>适用于 Windows 10 和 11 的安装程序，无需管理员权限。不想安装？可以下载<a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">便携版 zip</a>。</sub>
</p>

> [!NOTE]
> **目前界面为西班牙语。** 应用本身的多语言翻译已在计划中；本页面提供 23 种语言版本。
> 首次运行时，Windows SmartScreen 可能会提示“Windows 已保护你的电脑”，因为应用尚未进行代码签名：请点击
> **更多信息**，然后点击 **仍要运行**。

## 0.1.13 版本新功能

- **Lince Mini**：在任何应用中按 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>，找到文件后直接拖进 Premiere、Blender 或你的代码编辑器。
- **随所选内容而变的操作**：图片（转换、调整大小、压缩、元数据、比较）、压缩包（查看内容、解压到此处、检查）和代码项目（终端、编辑器、Git 状态和更改）。
- **文件夹个性化**：为文件夹设置专属的颜色、徽标、图标和背景。

完整列表见 [CHANGELOG.md](../../CHANGELOG.md)。

## 功能

### 外观和手感都像 Windows 11

标签页位于最顶部，工具栏横跨整个窗口，侧边栏收纳收藏夹、驱动器（带有显示占用程度的进度条）、网络和颜色标签。可使用浅色模式、深色模式，或跟随 Windows 的设置。

**地址栏。** 点击文件夹名称（或按 <kbd>Ctrl</kbd>+<kbd>L</kbd>）即可输入路径。最近访问的文件夹会以下拉列表显示，输入时还会建议匹配的子文件夹：用 <kbd>↑</kbd>/<kbd>↓</kbd> 选择，<kbd>Tab</kbd> 补全，<kbd>Enter</kbd> 前往。它还支持 `%VARIABLES%`、网络路径以及 `cmd` 或 `code .` 等命令。

![显示最近文件夹和建议的地址栏](../capturas/barra-direcciones.png)

**命令栏。** 新建文件夹或文本文档、剪切、复制、粘贴、重命名、共享和删除，另有**排序**和**查看**菜单。与 Windows 一样，选中的内容会带来专属操作：图片有*设置为桌面背景*和*向左/向右旋转*，压缩包有*全部解压缩*。

![打开排序菜单的命令栏](../capturas/barra-comandos.png)

### 四种查看文件夹的方式

**列表**：列可排序、可调整宽度，右侧是详细信息窗格。

![带详细信息窗格的列表视图](../capturas/principal.png)

**图标**：显示真实的缩略图，包括照片、视频、PDF、Office 文档和 3D 模型。每个文件都保留平常的图标或缩略图，角落的小角标让你一眼看出文件类型（支持 1,100 多种扩展名，风格参照 Material Icon Theme）。

![带缩略图和文件类型角标的图标](../capturas/iconos.png)

**与 Windows 一致的图标大小**：在查看菜单中选择超大、大、中、小图标，也可以用 <kbd>Ctrl</kbd> + 鼠标滚轮或状态栏中的滑块调到介于其间的任意大小。

![超大图标和查看菜单](../capturas/tamanos-iconos.png)

**分栏**，与 macOS 访达一样：每个文件夹在下一栏中打开，最后一栏预览文件。

![带 JSON 预览的分栏视图](../capturas/columnas.png)

**画廊**：上方是大预览图，下方是一排缩略图，用 <kbd>←</kbd> 和 <kbd>→</kbd> 浏览照片。

![画廊视图](../capturas/galeria.png)

### 几乎什么都能预览，无需打开其他应用

详细信息窗格会显示文件，按 <kbd>Space</kbd> 则放大打开（Quick Look）。无需安装其他程序。

**3D 模型**（glTF/GLB、FBX、3MF、STL 和 OBJ）会随鼠标移动而旋转。来自 Bambu Studio、PrusaSlicer 或 Cura 的 3MF 文件会显示其中附带的图片。

![详细信息窗格中的 3D 模型](../capturas/modelo-3d.png)

**PDF** 可查看所有页面，还支持 Word、Excel 和 PowerPoint。

![详细信息窗格中的 PDF](../capturas/pdf.png)

**视频和音频**带声音播放；在图标视图中，鼠标在视频上移动即可拖动预览，就像 YouTube 一样。

![详细信息窗格中的视频](../capturas/video.png)

**带语法高亮的代码**（约 30 种语言）和文本，可在窗格中查看，也可按 <kbd>Space</kbd> 查看。

![JavaScript 文件的快速查看](../capturas/vista-rapida-codigo.png)

**字体**无需安装即可查看，并显示名称和作者。

![字体预览](../capturas/fuente.png)

### 压缩包像文件夹一样打开

ZIP、RAR、7z、tar（.tar.gz、.tar.xz、.tar.bz2）和 ISO 双击即可打开，像普通文件夹一样浏览，内部同样有缩略图和预览。ZIP、7z 和 tar 可以直接在内部修改：粘贴、重命名、删除或添加文件夹。带密码的压缩包只需输入一次密码。

![ZIP 内部，带缩略图](../capturas/zip.png)

RAR 由一个用 Rust 编写的读取器读取，无需 WinRAR。

![RAR 内部，带代码预览](../capturas/rar.png)

**压缩**为 ZIP 或 7z，可选设置 AES-256 密码。

![压缩三张照片](../capturas/comprimir.png)

### 搜索

在整个驱动器中**即时搜索**：Lince 维护自己的文件名索引（类似 Everything），并通过 NTFS 更改日志进行更新。可在当前文件夹、其子文件夹或所有位置中搜索。

![搜索结果](../capturas/buscar.png)

**高级搜索**：点击搜索框中的筛选按钮（或按 <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>），可按类型、大小、日期、路径、文件内文本和正则表达式筛选，既可以点击筛选标签，也可以直接输入文字（`tipo:imagen tamaño:>60kb`）。保存的搜索会保留在侧边栏中。

![带筛选条件的高级搜索](../capturas/busqueda-avanzada.png)

### 工具

所有工具都在**工具**菜单（扳手图标）中，一键即达，每一项都附有一行说明。

![工具菜单](../capturas/herramientas.png)

**双窗格与比较。** 两个文件夹并排显示（<kbd>Ctrl</kbd>+<kbd>D</kbd>），方便在两者之间复制或移动。*比较*会标出只存在于一侧或有差异的内容。

![比较两个文件夹](../capturas/comparar.png)

**一步完成同步**：从左到右、从右到左、双向或镜像。执行前会先显示将要复制的内容。

![同步两个文件夹](../capturas/sincronizar.png)

**重复文件查找**：找出名称、大小和内容都相同的文件，按可释放的空间分组。保留最旧或最新的副本，其余的移到回收站。

![重复文件](../capturas/duplicados.png)

**磁盘占用图**：矩形大小与所占空间成正比，按类型着色并附有图例。点击文件夹即可进入。

![磁盘占用图](../capturas/mapa.png)

**文件夹大小**：按需在列表中计算（<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>）。

![列表中的文件夹大小](../capturas/tamanos-carpetas.png)

**通过 Wi-Fi 连接手机。** 用手机扫描二维码，即可把照片和视频发送到电脑，或在电脑上选择文件下载到手机。数据不经过互联网，手机上也无需安装任何应用。

![从手机接收文件](../capturas/telefono.png)

**颜色标签**可用于任何文件或文件夹，并列在侧边栏中，方便查看带有某个标签的所有文件。

![颜色标签](../capturas/etiquetas.png)

**批量重命名**（选中多个文件后按 <kbd>F2</kbd>）：查找和替换、在前面或后面添加文字、编号，并可预览每个新名称。

![批量重命名](../capturas/renombrar.png)

### 整理与保护

**整理**（命令栏，位于排序和查看旁边）：为每种文件类型创建一个文件夹，并把零散的文件移进去，可按扩展名（`pdf`、`html`、`jpg`……）或按种类（图片、文档、视频、代码、3D 模型……）。移动之前你能看到每一个文件夹，仍在下载或已打开的文件会留在原处，按 <kbd>Ctrl</kbd>+<kbd>Z</kbd> 即可全部还原。

![按文件类型整理文件夹](../capturas/organizar.png)

**暂存架**（<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>，或把文件拖到上面）：存放来自不同文件夹的文件的托盘。之后可以把它们全部复制或移动到当前所在的文件夹，或一起拖到任何应用中。

![放有多个文件夹中文件的暂存架](../capturas/estante.png)

**自动规则**：“下载文件夹里新来的文件，如果是 PDF，就移到文档\PDF\\{año}”。每个文件都会在下载完成后移动，无论 Lince 是打开着还是在后台运行；规则也可以复制而不是移动、匹配文件名的一部分，并应用到已有的文件上。每次移动都可以撤销。

![自动规则](../capturas/reglas.png)

**加密保险库**（新建 › 加密保险库）：受密码保护的文件夹，打开方式和普通文件夹一样，内部同样支持预览、拖放和重命名。关闭时，其内容乃至文件名都会被加密（AES-256）。Lince 转入后台时保险库会自动关闭，从中打开的文件也会从临时文件夹中清除。它是标准的 7z 文件，因此用 7-Zip 输入密码也能打开。

![打开的保险库内部](../capturas/boveda.png)

文件的**以前的版本**（右键 › 以前的版本）：Windows 本来就保存的副本，来自文件历史记录和卷影副本。可以打开某个版本、把它保存在文件旁边，或者还原（当前文件会移到回收站）。如果 Windows 没有保存副本，它会说明如何开启文件历史记录。

![文件的以前的版本](../capturas/versiones.png)

### Lince Mini

无论是在剪辑视频、在 Blender 里建模还是在写代码，按下 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>，鼠标旁边就会出现一个置顶的 Lince 小窗口。输入文字查找文件（或从暂存架、最近的文件夹和位置中浏览），然后把它直接拖进你正在用的应用。不用切换窗口，不用打开完整的文件管理器，也不会打断思路。<kbd>Ctrl</kbd>+单击可选中多个文件一起拖动，<kbd>Enter</kbd> 打开，<kbd>Ctrl</kbd>+<kbd>Enter</kbd> 在完整的 Lince 中显示该文件，按 <kbd>Esc</kbd> 或点击其他任何地方，一切都会恢复原样。

![Lince Mini](../capturas/mini.png)

### 随所选内容而变的操作

右键（或命令栏中出现的按钮）会把适合当前所选内容的操作放在最上面，没有子菜单，也没有用不上的选项：

- **图片**：转换为 PNG、JPG、WebP、BMP、TIFF 或 GIF；按百分比或最大尺寸调整大小；压缩为 JPG；编辑标题、作者、标记、备注和分级；在不重新压缩的情况下删除相机、GPS 等元数据；并排比较两张图片。始终会在原文件旁边新建一个文件，按 <kbd>Ctrl</kbd>+<kbd>Z</kbd> 即可删除它。
- **压缩包**：查看内容、解压到此处（不多建文件夹）、解压到文件夹，以及检查是否有损坏。
- **代码项目**（Rust、Node.js、Python、.NET、Go、Unity……或任何 Git 仓库）：打开终端，在 VS Code、Cursor、VSCodium 或 Zed 中打开文件夹，查看 Git 状态（分支、已更改的文件、最近一次提交）以及带颜色的更改内容。

![命令栏中的图片操作](../capturas/acciones-imagen.png)

![一次调整三张照片的大小](../capturas/redimensionar.png)

![压缩包操作](../capturas/acciones-zip.png)

![项目的 Git 更改](../capturas/git.png)

### 你的文件夹，你做主

**自定义文件夹**（在文件夹上右键）：颜色、徽标（图片、音乐、代码、Git、Blender、锁……）、用你自己的图片作图标，以及打开时用作背景的颜色或图片。这些设置由 Lince 自己保存，所以在任何驱动器上都能用，不会改动文件夹本身或它的 `desktop.ini`，重命名文件夹后设置也会跟着走。

![拥有专属颜色和徽标的文件夹](../capturas/identidad.png)

![自定义文件夹](../capturas/personalizar.png)

![带有专属背景的文件夹](../capturas/fondo.png)

### 所有命令和快捷键

**命令面板**（<kbd>Ctrl</kbd>+<kbd>P</kbd>）：输入你想做的事即可。

![命令面板](../capturas/paleta.png)

**设置**：外观、窗口按钮位于右侧或左侧、文件图标、默认视图、搜索、手机和 Windows 集成。

![设置](../capturas/ajustes.png)

**所有键盘快捷键均可修改**，一个命令还可以设置多个快捷键。

![键盘快捷键](../capturas/atajos.png)

### 深色模式

![深色模式](../capturas/oscuro.png)

### 此外

- **撤销和重做**（<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>），适用于复制、移动、重命名、删除、新建文件夹和压缩包。
- **复制队列**，支持暂停、显示速度和处理冲突。
- **标签页**可固定、重命名和调整顺序，还能用鼠标侧键后退和前进。
- **网络**：显示网络中的计算机和共享文件夹，或连接到 `\\server`（<kbd>Ctrl</kbd>+<kbd>K</kbd>）。
- **完整的 Windows 右键菜单**（7-Zip、Git、杀毒软件、“发送到”……），并可与任何其他应用互相拖放。
- **Windows 集成**（可选）：右键菜单中的“在 Lince 中打开”、<kbd>Win</kbd>+<kbd>E</kbd>，以及用 Lince Explorer 打开所有文件夹。只改动 `HKEY_CURRENT_USER`，可在设置中撤销。
- **随时待命**：关闭窗口后应用会隐藏并只占用很少的内存，因此再次打开几乎是瞬间完成。
- **屏幕阅读器**（讲述人、NVDA）可以读取界面。

## 有多快

在同一台电脑上测量（Ryzen、NVMe SSD、NVIDIA GT 1030、Windows 11），对比对象为 Windows 自带引擎。

| 任务 | Lince Explorer | Windows 自带引擎 |
|---|--:|--:|
| 打开含 100,000 个文件的文件夹，应用在后台运行 | **112 ms** | |
| 打开含 100,000 个文件的文件夹，冷启动 | **179 ms** | |
| 复制分布在 100 个文件夹中的 10,000 个 4 KB 文件 | **2.4 s** | 30 s |
| 将分布在 100 个文件夹中的 20,000 个文件移入回收站 | **9–13 ms** | 3.2 s |
| 按名称搜索含 230 万个条目的驱动器 | **24 ms** | |
| 打开含 100,000 个文件的文件夹时的内存占用 | **33 MB** | |
| 隐藏在后台时的内存占用 | **5–18 MB** | |

<details>
<summary><b>全部测量数据及测量方法</b></summary>

#### 打开文件夹

从启动应用到文件夹列表静止不动所用的时间：每 25 ms 用
`PrintWindow` 截取一次窗口，“就绪”指连续 500 ms 无变化之前的最后一次变化。预热后取三次运行的中位数。
窗口 / 就绪 / 内存（任务管理器中的数值）。冷启动时不加载驱动器索引。

| 冷启动 | Lince Explorer |
|---|---|
| 空文件夹 | 124 ms / **151 ms** / **21 MB** |
| 1,000 个文件 | 120 ms / **154 ms** / **26 MB** |
| 10,000 个文件 | 123 ms / **162 ms** / **26 MB** |
| 100,000 个文件 | 123 ms / **179 ms** / **33 MB** |

| 应用已在后台运行 | Lince Explorer |
|---|---|
| 空文件夹 | 90 ms / **103 ms** / **5 MB** |
| 1,000 个文件 | 94 ms / **107 ms** / **7 MB** |
| 10,000 个文件 | 90 ms / **105 ms** / **8 MB** |
| 100,000 个文件 | 98 ms / **112 ms** / **18 MB** |

#### 复制与删除

- 分布在 100 个文件夹中的 10,000 个 4 KB 文件，交替进行 8 轮，取中位数：Lince Explorer 2.42 s，Windows 复制引擎
  （文件资源管理器所用的引擎）29–31 s。小文件在 SSD 上每次并行复制 16 个，在机械硬盘上每次 1 个，在网络驱动器上每次 4 个。
- 将分布在 100 个文件夹中的 20,000 个文件移入回收站：9–13 ms，Windows 引擎 3.2 s。文件会以 Windows 相同的格式移入驱动器的
  `$Recycle.Bin`，因此桌面上的回收站可以看到并还原它们。

#### 搜索

- 使用索引按名称搜索整个 D: 盘（229 万个条目）：24 ms。在 C: 盘的某个文件夹下：8 ms。
- 在整台电脑上搜索 `fecha:hoy`（今天），基于三个驱动器的 NTFS 更改日志：2 s 内得到 4,494 个结果。
- 直接从 NTFS 主文件表（MFT）构建索引：USB 硬盘上 157 万个条目，用时 137 s。

#### 为什么这么快

- 自有的 Direct3D 11 窗口：第一帧由 WARP（Windows 的 CPU 渲染器，约 10 ms）绘制，同时显卡在另一个线程中启动，
  约一秒后由显卡接管，屏幕上看不出任何变化。
- 图标和文件类型缓存在磁盘上，因此第一帧就已完整。
- 使用 `GetFileInformationByHandleEx` 列出文件夹（100,000 个文件约 28 ms），并且任何磁盘操作都不会在窗口线程上运行。
- 在后台运行时，你打开的文件夹会在窗口仍隐藏时就列出，显示出来时已经绘制完毕。

</details>

## 键盘

<details>
<summary><b>显示所有快捷键</b></summary>

所有快捷键都可以在 设置 › 快捷键 中修改。

| 按键 | 功能 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> | 命令面板 |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Lince Mini，可在任何应用中使用 |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | 搜索 / 高级搜索 |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | 转到文件夹 |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | 新建标签页 / 关闭标签页 |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | 图标、列表、分栏、画廊 |
| <kbd>Space</kbd> | 快速查看 |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | 双窗格 / 切换侧 |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | 比较 / 同步两侧 |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | 复制 / 移动到另一侧 |
| <kbd>F2</kbd> | 重命名（选中多个时：批量重命名） |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | 移入回收站 / 永久删除 |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | 撤销 / 重做 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | 文件夹大小 / 磁盘占用图 |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | 显示隐藏项目 |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | 设置 |

</details>

## 安装

**安装程序**：下载 [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe)（Windows on ARM 请下载
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe)）并运行。它只为当前用户安装，因此不需要管理员权限（也可以改选“所有用户”），
会把 Lince Explorer 添加到“开始”菜单，并让你选择 Windows 集成：右键菜单中的“Open in Lince”、Win+E，以及默认用它打开文件夹。
可以像其他应用一样在 **设置 → 应用** 中卸载。

**便携版**：下载[便携版 zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
（[ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)），解压到任意位置并打开 `lince.exe`。

需要 Windows 10 或 11。设置保存在 `%APPDATA%\Lince`，搜索索引和缓存保存在 `%LOCALAPPDATA%\Lince`。

Lince Explorer 仅支持 Windows：它基于 Direct3D 11、Windows Shell、NTFS 日志和主文件表、Media Foundation
以及回收站构建。

<a id="build-from-source"></a>

### 从源码构建

需要 [Rust](https://rustup.rs) 1.100 或更高版本，以及 Visual Studio C++ 生成工具（Rust 的 MSVC 工具链要用它们进行链接）。

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

要构建安装程序，请安装 [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 或更高版本，然后运行
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss`（输出到 `dist\`）。

推送 `v0.2.0` 这样的标签后，[GitHub Actions](../../.github/workflows/release.yml) 会运行测试、构建 x64 和 ARM64 版本，
并将安装程序和便携版 zip 附加到发布版本中。

<details>
<summary><b>项目结构</b></summary>

| 文件夹 | 内容 |
|---|---|
| `src/gfx` | 窗口：winit、egui-winit 和 Direct3D 11 渲染器 |
| `src/app` | 你看到的一切：标签页、视图、预览、命令面板、设置、双窗格、同步、重复文件 |
| `src/search` | 驱动器索引、NTFS 日志以及遍历磁盘的搜索 |
| `src/archive` | ZIP、7z、RAR、tar 和 ISO：列出、读取、解压、编辑 |
| `src/win` | 所有与 Windows 交互的部分：列出文件、图标、Shell 菜单、回收站、视频、PDF、字体、3D |
| `src/core` | 带测试的纯逻辑：自然排序、查询、格式、逐行差异 |
| `vendor/egui-winit` | 修改了一行代码的 egui-winit，使 AltGr 可以输入文字 |

更多细节（西班牙语）：[功能](../../docs/FUNCIONES.md)、[架构](../../docs/ARQUITECTURA.md)、[性能](../../docs/RENDIMIENTO.md)。

</details>

## 参与贡献

欢迎提交错误报告、想法和拉取请求：请参阅 [CONTRIBUTING.md](../../CONTRIBUTING.md)。安全问题请按
[SECURITY.md](../../SECURITY.md) 中的说明私下报告。

## 致谢

- [egui](https://github.com/emilk/egui)、[winit](https://github.com/rust-windowing/winit)、[windows-rs](https://github.com/microsoft/windows-rs)、
  [zip](https://crates.io/crates/zip)、[sevenz-rust2](https://crates.io/crates/sevenz-rust2)、[rayon](https://crates.io/crates/rayon)
  以及 `Cargo.toml` 中的其他 crate。
- RAR 压缩包通过 [rarchive](https://crates.io/crates/rarchive)（MIT）读取，这是一个用 Rust 编写的 RAR 读取器。
- 文件类型图标来自 [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme)（MIT）。

## 许可证

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies。Lince Explorer 的名称、标志和图标位于 `docs/marca/` 和 `assets/`。
