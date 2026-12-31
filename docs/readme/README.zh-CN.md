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

## 0.1.0 版本新功能

首个公开版本：

- **即时搜索**：使用自建的文件名索引搜索整个驱动器，并通过 NTFS 更改日志保持实时更新；支持筛选（`tipo:imagen`、`tamaño:>100mb`、`fecha:7d`、`contiene:"text"`、`re:` 正则表达式）和保存的搜索。
- **四种视图**：带缩略图的图标、列表、分栏和画廊，并有标签页、侧边栏、颜色标签以及浅色或深色模式。
- 侧边面板**预览**，以及按 <kbd>Space</kbd> 打开的快速查看：图片、带声音的视频和音频、PDF、Word、Excel 和 PowerPoint、**带语法高亮的代码**、无需安装即可查看的**字体**，以及随鼠标移动旋转的 **3D 模型**（STL 和 OBJ）。
- **压缩包即文件夹**：ZIP、7z、RAR、tar 和 ISO。ZIP、7z 和 tar 可直接在内部编辑；可创建带 AES-256 密码的 ZIP 或 7z。
- **双窗格**：比较两个文件夹，并**一步完成同步**（单向、反向、双向或镜像）。
- **复制队列**：支持暂停、显示速度和处理冲突；几乎所有操作都可以**撤销**（<kbd>Ctrl</kbd>+<kbd>Z</kbd>）。
- **重复文件查找**、**磁盘占用图**，以及通过局域网扫描二维码**与手机互传文件**。
- **所有快捷键均可修改**，屏幕阅读器（讲述人、NVDA）可以读取界面。

完整列表见 [CHANGELOG.md](../../CHANGELOG.md)。

## 截图

| | |
|---|---|
| ![带预览的列表](../../docs/capturas/principal.png) 带预览窗格的**列表** | ![带缩略图的图标](../../docs/capturas/iconos.png) 带缩略图的**图标** |
| ![画廊](../../docs/capturas/galeria.png) **画廊**：大预览图加一排缩略图 | ![分栏](../../docs/capturas/columnas.png) **分栏**，与访达一样 |
| ![深色模式与代码](../../docs/capturas/oscuro-codigo.png) **深色模式**和彩色代码 | ![快速查看](../../docs/capturas/vista-rapida-codigo.png) 按 <kbd>Space</kbd> **快速查看** |
| ![3D 模型](../../docs/capturas/modelo-3d.png) 随鼠标旋转的 **3D 模型** | ![视频](../../docs/capturas/video.png) 移动鼠标即可拖动进度的**视频** |
| ![比较](../../docs/capturas/comparar.png) **双窗格**比较两个文件夹 | ![同步](../../docs/capturas/sincronizar.png) 一步完成**同步** |
| ![重复文件](../../docs/capturas/duplicados.png) 按名称、大小和内容查找**重复文件** | ![磁盘占用图](../../docs/capturas/mapa.png) **磁盘占用图** |
| ![命令面板](../../docs/capturas/paleta.png) **命令面板**（<kbd>Ctrl</kbd>+<kbd>P</kbd>） | ![快捷键](../../docs/capturas/atajos.png) **可自定义的快捷键** |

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

## 功能

- **浏览。** 可固定、重命名和调整顺序的标签页，用鼠标侧键前进和后退，双窗格，图标、列表、分栏
  和画廊视图，预览窗格，颜色标签，“此电脑”、回收站和网络共享。
- **搜索。** 驱动器文件名索引（类似 Everything），通过 NTFS 日志保持更新，可按类型、大小、
  日期、路径、内容和正则表达式筛选，保存的搜索显示在侧边栏中。
- **文件。** 撤销和重做，带预览的批量重命名，按需计算文件夹大小，完整的 Windows 右键菜单，与任何其他应用
  之间拖放，以及支持暂停和冲突处理的复制队列。
- **压缩包。** ZIP、7z、RAR、tar 和 ISO 像文件夹一样打开；ZIP、7z 和 tar 可直接在内部编辑。
- **工具。** 比较并同步两个文件夹，查找重复文件，磁盘占用图，以及通过 Wi-Fi 与手机互传文件。
- **Windows 集成。** 可选在右键菜单中加入“在 Lince 中打开”，接管 <kbd>Win</kbd>+<kbd>E</kbd>，以及用 Lince
  Explorer 打开所有文件夹。只改动 `HKEY_CURRENT_USER`，可在设置中撤销。
- **后台运行。** 关闭窗口后应用会隐藏并只占用很少的内存，因此再次打开几乎是瞬间完成。

<details>
<summary><b>键盘</b></summary>

所有快捷键都可以在 设置 › 快捷键 中修改。

| 按键 | 功能 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> 或 <kbd>F1</kbd> | 命令面板（在任何应用中按 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>） |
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
