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
  <b>Русский</b> ·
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

<img alt="Lince Explorer — файловый менеджер с открытым исходным кодом для Windows, написанный на Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Файловый менеджер для Windows, который никогда не ждёт диск.</b><br>
  Мгновенный поиск, вкладки, две панели, архивы, которые открываются как папки, и предпросмотр по <kbd>Space</kbd>.<br>
  Выглядит как Finder из macOS. Написан с нуля на Rust. Открытый исходный код.
</p>

<p align="center"><sub>Разработка: <b>CloudBird Technologies</b> · Автор: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 с</h3>на открытие папки со 100 000 файлов<br><sub>0,18 с при холодном старте</sub></td>
    <td align="center" width="25%"><h3>12×</h3>быстрее копирование 10 000 мелких файлов<br><sub>2,4 с, у движка Windows — 30 с</sub></td>
    <td align="center" width="25%"><h3>0,01 с</h3>на отправку 20 000 файлов в корзину<br><sub>у движка Windows — 3,2 с</sub></td>
    <td align="center" width="25%"><h3>24 мс</h3>на поиск по имени среди 2,3 миллиона файлов<br><sub>собственный индекс ваших дисков</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Последняя версия" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Загрузки" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 и 11, x64 и ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Написан на Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Лицензия MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Скачать для Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Скачать для Windows на ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Сборка из исходников" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Установщик для Windows 10 и 11, права администратора не нужны. Не хотите ничего устанавливать? Скачайте <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">портативный zip</a>.</sub>
</p>

> [!NOTE]
> **Пока интерфейс только на испанском.** Перевод самого приложения запланирован; эта страница доступна на 23 языках.
> При первом запуске Windows SmartScreen может сообщить «Система Windows защитила ваш компьютер», потому что у приложения пока нет цифровой подписи: нажмите
> **Подробнее**, а затем **Выполнить в любом случае**.

## Что нового в 0.1.0

Первый публичный релиз:

- **Мгновенный поиск** по целым дискам с собственным индексом имён, который обновляется по журналу изменений NTFS, плюс фильтры (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, регулярные выражения `re:`) и сохранённые поиски.
- **Четыре вида**: значки с миниатюрами, список, колонки и галерея, а также вкладки, боковая панель, цветные метки и светлая или тёмная тема.
- **Предпросмотр** в боковой панели и быстрый просмотр по <kbd>Space</kbd>: изображения, видео и аудио со звуком, PDF, Word, Excel и PowerPoint, **код с подсветкой синтаксиса**, **шрифты** без установки и **3D-модели** (STL и OBJ), которые поворачиваются вслед за мышью.
- **Архивы как папки**: ZIP, 7z, RAR, tar и ISO. ZIP, 7z и tar можно редактировать прямо внутри; можно создавать ZIP или 7z с паролем AES-256.
- **Две панели**, чтобы сравнить две папки и **синхронизировать их за один шаг** (в одну сторону, в другую, в обе или зеркально).
- **Очередь копирования** с паузой, скоростью и разрешением конфликтов, а также **отмена** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) почти любого действия.
- **Поиск дубликатов**, **карта занятого места** и **передача файлов на телефон и с телефона** по локальной сети через QR-код.
- **Любое сочетание клавиш можно изменить**, а программы чтения с экрана (Экранный диктор, NVDA) умеют читать интерфейс.

Полный список — в [CHANGELOG.md](../../CHANGELOG.md).

## Скриншоты

| | |
|---|---|
| ![Список с предпросмотром](../../docs/capturas/principal.png) **Список** с панелью предпросмотра | ![Значки с миниатюрами](../../docs/capturas/iconos.png) **Значки** с миниатюрами |
| ![Галерея](../../docs/capturas/galeria.png) **Галерея**: крупный предпросмотр и лента миниатюр | ![Колонки](../../docs/capturas/columnas.png) **Колонки**, как в Finder |
| ![Тёмная тема с кодом](../../docs/capturas/oscuro-codigo.png) **Тёмная тема** и код с подсветкой | ![Быстрый просмотр](../../docs/capturas/vista-rapida-codigo.png) **Быстрый просмотр** по <kbd>Space</kbd> |
| ![3D-модель](../../docs/capturas/modelo-3d.png) **3D-модели**, которые вращаются мышью | ![Видео](../../docs/capturas/video.png) **Видео**, которое перематывается движением мыши |
| ![Сравнение](../../docs/capturas/comparar.png) **Две панели** сравнивают две папки | ![Синхронизация](../../docs/capturas/sincronizar.png) **Синхронизация** за один шаг |
| ![Дубликаты](../../docs/capturas/duplicados.png) **Дубликаты** по имени, размеру и содержимому | ![Карта диска](../../docs/capturas/mapa.png) **Карта занятого места** |
| ![Палитра команд](../../docs/capturas/paleta.png) **Палитра команд** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Сочетания клавиш](../../docs/capturas/atajos.png) **Настраиваемые сочетания клавиш** |

## Насколько быстро

Замеры на одном ПК (Ryzen, NVMe SSD, NVIDIA GT 1030, Windows 11) в сравнении с движком самой Windows.

| Задача | Lince Explorer | Движок Windows |
|---|--:|--:|
| Открыть папку со 100 000 файлов, приложение в фоне | **112 мс** | |
| Открыть папку со 100 000 файлов, холодный старт | **179 мс** | |
| Скопировать 10 000 файлов по 4 КБ в 100 папках | **2,4 с** | 30 с |
| Отправить в корзину 20 000 файлов из 100 папок | **9–13 мс** | 3,2 с |
| Найти по имени на диске с 2,3 миллиона записей | **24 мс** | |
| Память с открытой папкой на 100 000 файлов | **33 МБ** | |
| Память в скрытом виде в фоне | **5–18 МБ** | |

<details>
<summary><b>Все замеры и как они проводились</b></summary>

#### Открытие папки

Время от запуска приложения до момента, когда список папки перестаёт меняться: окно снимается через
`PrintWindow` каждые 25 мс, а «готово» — это последнее изменение перед 500 мс без изменений. Медиана трёх запусков после прогрева.
Окно / готово / память (по данным диспетчера задач). Индекс дисков при холодном старте не загружается.

| Холодный старт | Lince Explorer |
|---|---|
| Пустая папка | 124 мс / **151 мс** / **21 МБ** |
| 1 000 файлов | 120 мс / **154 мс** / **26 МБ** |
| 10 000 файлов | 123 мс / **162 мс** / **26 МБ** |
| 100 000 файлов | 123 мс / **179 мс** / **33 МБ** |

| Приложение уже работает в фоне | Lince Explorer |
|---|---|
| Пустая папка | 90 мс / **103 мс** / **5 МБ** |
| 1 000 файлов | 94 мс / **107 мс** / **7 МБ** |
| 10 000 файлов | 90 мс / **105 мс** / **8 МБ** |
| 100 000 файлов | 98 мс / **112 мс** / **18 МБ** |

#### Копирование и удаление

- 10 000 файлов по 4 КБ в 100 папках, 8 чередующихся прогонов, медиана: Lince Explorer 2,42 с, движок копирования Windows
  (тот, что использует Проводник) 29–31 с. Мелкие файлы копируются по 16 одновременно на SSD, по одному на жёстких дисках и по 4 на сетевых дисках.
- 20 000 файлов из 100 папок в корзину: 9–13 мс, движок Windows 3,2 с. Файлы перемещаются в папку диска
  `$Recycle.Bin` в том же формате, что использует Windows, поэтому корзина на рабочем столе видит их и может восстановить.

#### Поиск

- По имени по всему диску D: (2,29 миллиона записей) с индексом: 24 мс. Внутри одной папки на C:: 8 мс.
- `fecha:hoy` (сегодня) по всему ПК, по журналам изменений NTFS трёх дисков: 4 494 результата за 2 с.
- Построение индекса напрямую из главной таблицы файлов NTFS (MFT): 1,57 миллиона записей на жёстком USB-диске за 137 с.

#### Почему так быстро

- Собственное окно на Direct3D 11: первый кадр рисует WARP (программный рендерер Windows на CPU, ~10 мс), пока видеокарта запускается
  в другом потоке, а через секунду видеокарта перехватывает работу, и на экране при этом ничего не меняется.
- Значки и типы файлов кешируются на диске, поэтому первый кадр сразу полный.
- Содержимое папок читается через `GetFileInformationByHandleEx` (100 000 файлов за ~28 мс), и никакая работа с диском не выполняется в потоке окна.
- В фоновом режиме открываемая папка считывается, пока окно ещё скрыто, и появляется уже отрисованной.

</details>

## Что умеет

- **Навигация.** Вкладки, которые можно закреплять, переименовывать и переставлять, назад и вперёд боковыми кнопками мыши, две панели, значки, список, колонки
  и галерея, панель предпросмотра, цветные метки, «Этот компьютер», корзина и сетевые папки.
- **Поиск.** Индекс имён на ваших дисках (как в Everything), который обновляется по журналу NTFS, с фильтрами по типу, размеру,
  дате, пути, содержимому и регулярным выражениям, а также сохранённые поиски в боковой панели.
- **Файлы.** Отмена и повтор, массовое переименование с предпросмотром, размеры папок по запросу, полное контекстное меню Windows, перетаскивание
  в любые другие приложения и из них, очередь копирования с паузой и разрешением конфликтов.
- **Архивы.** ZIP, 7z, RAR, tar и ISO открываются как папки; ZIP, 7z и tar можно редактировать прямо внутри.
- **Инструменты.** Сравнение и синхронизация двух папок, поиск дубликатов, карта занятого места и передача файлов на телефон и с него по Wi-Fi.
- **Windows.** По желанию: пункт «Открыть в Lince» в контекстном меню, <kbd>Win</kbd>+<kbd>E</kbd> и открытие всех папок через Lince
  Explorer. Затрагивается только `HKEY_CURRENT_USER`, а отменить всё можно в настройках.
- **Фоновый режим.** После закрытия окно остаётся скрытым и занимает совсем мало памяти, поэтому снова открывается почти мгновенно.

<details>
<summary><b>Клавиатура</b></summary>

Любое сочетание можно изменить в разделе Настройки › Сочетания клавиш.

| Клавиши | Что делают |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> или <kbd>F1</kbd> | Палитра команд (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> из любого приложения) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Поиск / расширенный поиск |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Перейти к папке |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Новая вкладка / закрыть вкладку |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Значки, список, колонки, галерея |
| <kbd>Space</kbd> | Быстрый просмотр |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Две панели / переключить сторону |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Сравнить / синхронизировать обе стороны |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Копировать / переместить на другую сторону |
| <kbd>F2</kbd> | Переименовать (если выбрано несколько — массовое переименование) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | В корзину / удалить безвозвратно |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Отменить / повторить |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Размеры папок / карта занятого места |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Показать скрытые элементы |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Настройки |

</details>

## Установка

**Установщик:** скачайте [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (или
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) для Windows на ARM) и запустите его. Он устанавливает программу только для вашей учётной записи,
поэтому не просит прав администратора (вместо этого можно выбрать установку «для всех пользователей»), добавляет Lince Explorer в меню «Пуск»
и позволяет выбрать интеграцию с Windows: "Open in Lince" в контекстном меню, Win+E и открытие папок по умолчанию.
Удаляется через **Параметры → Приложения**, как любая другая программа.

**Портативная версия:** скачайте [портативный zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), распакуйте в любое место и запустите `lince.exe`.

Нужна Windows 10 или 11. Настройки хранятся в `%APPDATA%\Lince`, а поисковый индекс и кеши — в `%LOCALAPPDATA%\Lince`.

Lince Explorer работает только в Windows: он построен на Direct3D 11, оболочке Windows, журнале NTFS и главной таблице файлов (MFT), Media Foundation
и корзине.

<a id="build-from-source"></a>

### Сборка из исходников

Понадобятся [Rust](https://rustup.rs) 1.100 или новее и инструменты сборки Visual Studio C++ (с ними выполняет компоновку MSVC-тулчейн Rust).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Чтобы собрать установщик, установите [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 или новее и выполните
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (результат появится в `dist\`).

Если отправить тег вроде `v0.2.0`, [GitHub Actions](../../.github/workflows/release.yml) запустит тесты, соберёт x64 и ARM64 и прикрепит
установщики и портативные zip-архивы к релизу.

<details>
<summary><b>Структура проекта</b></summary>

| Папка | Что внутри |
|---|---|
| `src/gfx` | Окно: winit, egui-winit и рендерер на Direct3D 11 |
| `src/app` | Всё, что вы видите: вкладки, виды, предпросмотр, палитра, настройки, две панели, синхронизация, дубликаты |
| `src/search` | Индекс дисков, журнал NTFS и поиск обходом диска |
| `src/archive` | ZIP, 7z, RAR, tar и ISO: список содержимого, чтение, распаковка, редактирование |
| `src/win` | Всё, что общается с Windows: чтение папок, значки, меню оболочки, корзина, видео, PDF, шрифты, 3D |
| `src/core` | Чистая логика с тестами: естественная сортировка, запросы, форматы, построчные различия |
| `vendor/egui-winit` | egui-winit с исправлением в одну строку, чтобы AltGr вводил текст |

Подробнее (на испанском): [возможности](../../docs/FUNCIONES.md), [архитектура](../../docs/ARQUITECTURA.md), [производительность](../../docs/RENDIMIENTO.md).

</details>

## Участие

Сообщения об ошибках, идеи и pull request'ы приветствуются: см. [CONTRIBUTING.md](../../CONTRIBUTING.md). О проблемах безопасности, пожалуйста, сообщайте приватно,
как описано в [SECURITY.md](../../SECURITY.md).

## Благодарности

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  и остальные крейты из `Cargo.toml`.
- RAR-архивы читаются с помощью [rarchive](https://crates.io/crates/rarchive) (MIT) — библиотеки для чтения RAR, написанной на Rust.
- Значки типов файлов взяты из [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Лицензия

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Название, логотип и значок Lince Explorer находятся в `docs/marca/` и `assets/`.
