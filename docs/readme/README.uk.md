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
  <b>Українська</b> ·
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

<img alt="Lince Explorer — файловий менеджер з відкритим кодом для Windows, написаний на Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Файловий менеджер для Windows, який ніколи не чекає на диск.</b><br>
  Миттєвий пошук, вкладки, дві панелі, архіви, що відкриваються як папки, і попередній перегляд на <kbd>Space</kbd>.<br>
  Виглядає як Finder з macOS. Написаний з нуля на Rust. Відкритий код.
</p>

<p align="center"><sub>Розробка: <b>CloudBird Technologies</b> · Автор: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 с</h3>на відкриття папки зі 100 000 файлів<br><sub>0,18 с під час холодного старту</sub></td>
    <td align="center" width="25%"><h3>12×</h3>швидше копіювання 10 000 дрібних файлів<br><sub>2,4 с, у рушія Windows — 30 с</sub></td>
    <td align="center" width="25%"><h3>0,01 с</h3>на переміщення 20 000 файлів до кошика<br><sub>у рушія Windows — 3,2 с</sub></td>
    <td align="center" width="25%"><h3>24 мс</h3>на пошук за назвою серед 2,3 мільйона файлів<br><sub>власний індекс ваших дисків</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Остання версія" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Завантаження" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 і 11, x64 і ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Написаний на Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Ліцензія MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Завантажити для Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Завантажити для Windows на ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Зібрати з вихідного коду" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Інсталятор для Windows 10 і 11, права адміністратора не потрібні. Не хочете нічого встановлювати? Завантажте <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">портативний zip</a>.</sub>
</p>

> [!NOTE]
> **Поки що інтерфейс лише іспанською.** Переклад самого застосунку заплановано; ця сторінка доступна 23 мовами.
> Під час першого запуску Windows SmartScreen може показати «Windows захистила ваш ПК», бо застосунок ще не має цифрового підпису: натисніть
> **Докладніше**, а потім **Усе одно запустити**.

## Що нового в 0.1.0

Перший публічний випуск:

- **Миттєвий пошук** цілими дисками з власним індексом назв, який оновлюється за журналом змін NTFS, а також фільтри (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, регулярні вирази `re:`) і збережені пошуки.
- **Чотири види**: значки з мініатюрами, список, стовпці та галерея, а ще вкладки, бічна панель, кольорові мітки та світла або темна тема.
- **Попередній перегляд** у бічній панелі та швидкий перегляд на <kbd>Space</kbd>: зображення, відео й аудіо зі звуком, PDF, Word, Excel і PowerPoint, **код із підсвіткою синтаксису**, **шрифти** без встановлення та **3D-моделі** (STL і OBJ), що обертаються слідом за мишею.
- **Архіви як папки**: ZIP, 7z, RAR, tar та ISO. ZIP, 7z і tar можна редагувати просто всередині; можна створювати ZIP або 7z з паролем AES-256.
- **Дві панелі**, щоб порівняти дві папки та **синхронізувати їх за один крок** (в один бік, в інший, в обидва або дзеркально).
- **Черга копіювання** з паузою, швидкістю та розв'язанням конфліктів, а також **скасування** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) майже будь-якої дії.
- **Пошук дублікатів**, **мапа зайнятого місця** та **передавання файлів на телефон і з телефона** локальною мережею через QR-код.
- **Будь-яке сполучення клавіш можна змінити**, а програми читання з екрана (Диктор, NVDA) можуть читати інтерфейс.

Повний список — у [CHANGELOG.md](../../CHANGELOG.md).

## Знімки екрана

| | |
|---|---|
| ![Список із попереднім переглядом](../../docs/capturas/principal.png) **Список** з панеллю попереднього перегляду | ![Значки з мініатюрами](../../docs/capturas/iconos.png) **Значки** з мініатюрами |
| ![Галерея](../../docs/capturas/galeria.png) **Галерея**: великий попередній перегляд і стрічка мініатюр | ![Стовпці](../../docs/capturas/columnas.png) **Стовпці**, як у Finder |
| ![Темна тема з кодом](../../docs/capturas/oscuro-codigo.png) **Темна тема** і код із підсвіткою | ![Швидкий перегляд](../../docs/capturas/vista-rapida-codigo.png) **Швидкий перегляд** на <kbd>Space</kbd> |
| ![3D-модель](../../docs/capturas/modelo-3d.png) **3D-моделі**, що обертаються мишею | ![Відео](../../docs/capturas/video.png) **Відео**, яке перемотується рухом миші |
| ![Порівняння](../../docs/capturas/comparar.png) **Дві панелі** порівнюють дві папки | ![Синхронізація](../../docs/capturas/sincronizar.png) **Синхронізація** за один крок |
| ![Дублікати](../../docs/capturas/duplicados.png) **Дублікати** за назвою, розміром і вмістом | ![Мапа диска](../../docs/capturas/mapa.png) **Мапа зайнятого місця** |
| ![Палітра команд](../../docs/capturas/paleta.png) **Палітра команд** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Сполучення клавіш](../../docs/capturas/atajos.png) **Налаштовувані сполучення клавіш** |

## Наскільки швидко

Виміряно на одному ПК (Ryzen, NVMe SSD, NVIDIA GT 1030, Windows 11) у порівнянні з рушієм самої Windows.

| Завдання | Lince Explorer | Рушій Windows |
|---|--:|--:|
| Відкрити папку зі 100 000 файлів, застосунок у фоні | **112 мс** | |
| Відкрити папку зі 100 000 файлів, холодний старт | **179 мс** | |
| Скопіювати 10 000 файлів по 4 КБ у 100 папках | **2,4 с** | 30 с |
| Перемістити до кошика 20 000 файлів зі 100 папок | **9–13 мс** | 3,2 с |
| Знайти за назвою на диску з 2,3 мільйона записів | **24 мс** | |
| Пам'ять із відкритою папкою на 100 000 файлів | **33 МБ** | |
| Пам'ять у прихованому стані у фоні | **5–18 МБ** | |

<details>
<summary><b>Усі вимірювання і як їх проводили</b></summary>

#### Відкриття папки

Час від запуску застосунку до моменту, коли список папки перестає змінюватися: вікно знімається через
`PrintWindow` кожні 25 мс, а «готово» — це остання зміна перед 500 мс без змін. Медіана трьох запусків після прогріву.
Вікно / готово / пам'ять (за даними диспетчера завдань). Індекс дисків під час холодного старту не завантажується.

| Холодний старт | Lince Explorer |
|---|---|
| Порожня папка | 124 мс / **151 мс** / **21 МБ** |
| 1 000 файлів | 120 мс / **154 мс** / **26 МБ** |
| 10 000 файлів | 123 мс / **162 мс** / **26 МБ** |
| 100 000 файлів | 123 мс / **179 мс** / **33 МБ** |

| Застосунок уже працює у фоні | Lince Explorer |
|---|---|
| Порожня папка | 90 мс / **103 мс** / **5 МБ** |
| 1 000 файлів | 94 мс / **107 мс** / **7 МБ** |
| 10 000 файлів | 90 мс / **105 мс** / **8 МБ** |
| 100 000 файлів | 98 мс / **112 мс** / **18 МБ** |

#### Копіювання та видалення

- 10 000 файлів по 4 КБ у 100 папках, 8 почергових прогонів, медіана: Lince Explorer 2,42 с, рушій копіювання Windows
  (той, що використовує Провідник) 29–31 с. Дрібні файли копіюються по 16 одночасно на SSD, по одному на жорстких дисках і по 4 на мережевих дисках.
- 20 000 файлів зі 100 папок до кошика: 9–13 мс, рушій Windows 3,2 с. Файли переміщуються в папку диска
  `$Recycle.Bin` у тому самому форматі, що й у Windows, тому кошик на робочому столі бачить їх і може відновити.

#### Пошук

- За назвою по всьому диску D: (2,29 мільйона записів) з індексом: 24 мс. У межах однієї папки на C:: 8 мс.
- `fecha:hoy` (сьогодні) по всьому ПК, за журналами змін NTFS трьох дисків: 4 494 результати за 2 с.
- Побудова індексу безпосередньо з головної таблиці файлів NTFS (MFT): 1,57 мільйона записів на жорсткому USB-диску за 137 с.

#### Чому так швидко

- Власне вікно на Direct3D 11: перший кадр малює WARP (програмний рендерер Windows на CPU, ~10 мс), поки відеокарта запускається
  в іншому потоці, а за секунду відеокарта перебирає роботу на себе, і на екрані нічого не змінюється.
- Значки й типи файлів кешуються на диску, тож перший кадр одразу повний.
- Вміст папок читається через `GetFileInformationByHandleEx` (100 000 файлів за ~28 мс), і жодна робота з диском не виконується в потоці вікна.
- У фоновому режимі папка, яку ви відкриваєте, зчитується, поки вікно ще приховане, і з'являється вже відмальованою.

</details>

## Що вміє

- **Навігація.** Вкладки, які можна закріплювати, перейменовувати й переставляти, назад і вперед бічними кнопками миші, дві панелі, значки, список, стовпці
  та галерея, панель попереднього перегляду, кольорові мітки, «Цей ПК», кошик і мережеві папки.
- **Пошук.** Індекс назв на ваших дисках (як в Everything), що оновлюється за журналом NTFS, з фільтрами за типом, розміром,
  датою, шляхом, вмістом і регулярними виразами, а також збережені пошуки в бічній панелі.
- **Файли.** Скасування й повторення, масове перейменування з попереднім переглядом, розміри папок на запит, повне контекстне меню Windows, перетягування
  в будь-які інші застосунки й з них, черга копіювання з паузою та розв'язанням конфліктів.
- **Архіви.** ZIP, 7z, RAR, tar та ISO відкриваються як папки; ZIP, 7z і tar можна редагувати просто всередині.
- **Інструменти.** Порівняння та синхронізація двох папок, пошук дублікатів, мапа зайнятого місця й передавання файлів на телефон і з нього через Wi-Fi.
- **Windows.** За бажанням: пункт «Відкрити в Lince» у контекстному меню, <kbd>Win</kbd>+<kbd>E</kbd> і відкриття всіх папок через Lince
  Explorer. Змінюється лише `HKEY_CURRENT_USER`, а скасувати все можна в налаштуваннях.
- **Фоновий режим.** Після закриття вікно лишається прихованим і займає зовсім мало пам'яті, тож знову відкривається майже миттєво.

<details>
<summary><b>Клавіатура</b></summary>

Будь-яке сполучення можна змінити в розділі Налаштування › Сполучення клавіш.

| Клавіші | Що роблять |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> або <kbd>F1</kbd> | Палітра команд (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> з будь-якого застосунку) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Пошук / розширений пошук |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Перейти до папки |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Нова вкладка / закрити вкладку |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Значки, список, стовпці, галерея |
| <kbd>Space</kbd> | Швидкий перегляд |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Дві панелі / перемкнути бік |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Порівняти / синхронізувати обидва боки |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Копіювати / перемістити на інший бік |
| <kbd>F2</kbd> | Перейменувати (якщо вибрано кілька — масове перейменування) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | До кошика / видалити назавжди |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Скасувати / повторити |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Розміри папок / мапа зайнятого місця |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Показати приховані елементи |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Налаштування |

</details>

## Встановлення

**Інсталятор:** завантажте [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (або
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) для Windows на ARM) і запустіть його. Він встановлює програму лише для вашого облікового запису,
тому не просить прав адміністратора (натомість можна вибрати встановлення «для всіх користувачів»), додає Lince Explorer до меню «Пуск»
і дає змогу вибрати інтеграцію з Windows: "Open in Lince" у контекстному меню, Win+E та відкриття папок за замовчуванням.
Видаляється через **Настройки → Програми**, як будь-яка інша програма.

**Портативна версія:** завантажте [портативний zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), розпакуйте будь-куди й запустіть `lince.exe`.

Потрібна Windows 10 або 11. Налаштування зберігаються в `%APPDATA%\Lince`, а пошуковий індекс і кеші — в `%LOCALAPPDATA%\Lince`.

Lince Explorer працює лише у Windows: він побудований на Direct3D 11, оболонці Windows, журналі NTFS і головній таблиці файлів (MFT), Media Foundation
та кошику.

<a id="build-from-source"></a>

### Збирання з вихідного коду

Знадобляться [Rust](https://rustup.rs) 1.100 або новіший та інструменти збирання Visual Studio C++ (з ними виконує компонування MSVC-тулчейн Rust).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Щоб зібрати інсталятор, установіть [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 або новішу версію й виконайте
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (результат з’явиться в `dist\`).

Якщо надіслати тег на кшталт `v0.2.0`, [GitHub Actions](../../.github/workflows/release.yml) запустить тести, збере x64 і ARM64 та додасть
інсталятори й портативні zip-архіви до випуску.

<details>
<summary><b>Структура проєкту</b></summary>

| Папка | Що всередині |
|---|---|
| `src/gfx` | Вікно: winit, egui-winit і рендерер на Direct3D 11 |
| `src/app` | Усе, що ви бачите: вкладки, види, попередній перегляд, палітра, налаштування, дві панелі, синхронізація, дублікати |
| `src/search` | Індекс дисків, журнал NTFS і пошук обходом диска |
| `src/archive` | ZIP, 7z, RAR, tar та ISO: список вмісту, читання, розпакування, редагування |
| `src/win` | Усе, що спілкується з Windows: читання папок, значки, меню оболонки, кошик, відео, PDF, шрифти, 3D |
| `src/core` | Чиста логіка з тестами: природне сортування, запити, формати, порядкові відмінності |
| `vendor/egui-winit` | egui-winit з виправленням в один рядок, щоб AltGr вводив текст |

Докладніше (іспанською): [можливості](../../docs/FUNCIONES.md), [архітектура](../../docs/ARQUITECTURA.md), [продуктивність](../../docs/RENDIMIENTO.md).

</details>

## Участь

Повідомлення про помилки, ідеї та pull request'и вітаються: див. [CONTRIBUTING.md](../../CONTRIBUTING.md). Про проблеми безпеки, будь ласка, повідомляйте приватно,
як описано в [SECURITY.md](../../SECURITY.md).

## Подяки

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  та решта крейтів із `Cargo.toml`.
- RAR-архіви читаються за допомогою [rarchive](https://crates.io/crates/rarchive) (MIT) — бібліотеки для читання RAR, написаної на Rust.
- Значки типів файлів узято з [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Ліцензія

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Назва, логотип і значок Lince Explorer містяться в `docs/marca/` та `assets/`.
