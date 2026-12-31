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
  <b>Oʻzbekcha</b>
</p>

<img alt="Lince Explorer: Windows uchun Rust tilida yozilgan ochiq kodli fayl menejeri" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Diskni hech qachon kutmaydigan Windows fayl menejeri.</b><br>
  Bir zumda qidiruv, varaqlar, ikki panel, papka kabi ochiladigan arxivlar va <kbd>Space</kbd> bilan oldindan koʻrish.<br>
  macOS Finder’ga oʻxshaydi. Rust tilida noldan yozilgan. Ochiq kodli.
</p>

<p align="center"><sub>Ishlab chiquvchi: <b>CloudBird Technologies</b> · Muallif: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>100 000 faylli papkani ochish uchun<br><sub>sovuq ishga tushirishda 0,18 s</sub></td>
    <td align="center" width="25%"><h3>12×</h3>10 000 ta kichik faylni tezroq nusxalash<br><sub>2,4 s, Windows’ning oʻz mexanizmi: 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>20 000 ta faylni Savatga yuborish uchun<br><sub>Windows’ning oʻz mexanizmi: 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>2,3 million fayl orasidan nomi boʻyicha qidirish uchun<br><sub>disklaringizning oʻz indeksi</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Soʻnggi versiya" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Yuklab olishlar" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 va 11, x64 va ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Rust tilida yozilgan" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT litsenziyasi" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Windows uchun yuklab olish (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="ARM’dagi Windows uchun yuklab olish (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Manba koddan yigʻish" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Windows 10 va 11 uchun oʻrnatuvchi, administrator huquqlari kerak emas. Oʻrnatishni istamaysizmi? <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">Portativ zip</a> faylini yuklab oling.</sub>
</p>

> [!NOTE]
> **Hozircha interfeys ispan tilida.** Ilovaning oʻzini tarjima qilish rejalashtirilgan; bu sahifa 23 tilda mavjud.
> Ilova hali kod imzosiga ega boʻlmagani uchun Windows SmartScreen birinchi marta “Windows kompyuteringizni himoya qildi” deyishi mumkin:
> **Batafsil**, soʻng **Baribir ishga tushirish** tugmasini bosing.

## 0.1.0 versiyasida nima yangi

Birinchi ommaviy reliz:

- NTFS oʻzgarishlar jurnali orqali yangilanib turadigan oʻz nomlar indeksi bilan butun disklar boʻylab **bir zumda qidiruv**, shuningdek filtrlar (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, `re:` muntazam ifodalari) va saqlangan qidiruvlar.
- **Toʻrt koʻrinish**: eskizli belgilar, roʻyxat, ustunlar va galereya, shuningdek varaqlar, yon panel, rangli teglar hamda yorugʻ yoki qorongʻi rejim.
- Yon panelda **oldindan koʻrish** va <kbd>Space</kbd> bilan Tezkor koʻrish: rasmlar, ovozli video va audio, PDF, Word, Excel va PowerPoint, **sintaksisi rangli kod**, oʻrnatmasdan **shriftlar** va sichqoncha harakatiga qarab aylanadigan **3D modellar** (STL va OBJ).
- **Papka kabi arxivlar**: ZIP, 7z, RAR, tar va ISO. ZIP, 7z va tar ichidan tahrirlanadi; AES-256 parolli ZIP yoki 7z yaratish mumkin.
- Ikki papkani solishtirish va ularni **bir qadamda sinxronlash** uchun **ikki panel** (bir tomonga, teskari tomonga, ikki tomonga yoki koʻzgu rejimida).
- Pauza, tezlik va ziddiyatlarni hal qilish imkoniyatli **nusxalash navbati** hamda deyarli hamma narsa uchun **bekor qilish** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>).
- **Dublikatlarni topish**, **disk bandligi xaritasi** va QR kod orqali mahalliy tarmoqda **telefonga fayl yuborish va telefondan fayl olish**.
- **Har bir klaviatura yorligʻini oʻzgartirish mumkin**, ekran oʻqish dasturlari (Hikoyachi, NVDA) esa interfeysni oʻqiy oladi.

Toʻliq roʻyxat [CHANGELOG.md](../../CHANGELOG.md) faylida.

## Skrinshotlar

| | |
|---|---|
| ![Oldindan koʻrishli roʻyxat](../../docs/capturas/principal.png) Oldindan koʻrish paneli bilan **roʻyxat** | ![Eskizli belgilar](../../docs/capturas/iconos.png) Eskizli **belgilar** |
| ![Galereya](../../docs/capturas/galeria.png) **Galereya**: katta oldindan koʻrish va eskizlar tasmasi | ![Ustunlar](../../docs/capturas/columnas.png) Finder’dagidek **ustunlar** |
| ![Kodli qorongʻi rejim](../../docs/capturas/oscuro-codigo.png) **Qorongʻi rejim** va rangli kod | ![Tezkor koʻrish](../../docs/capturas/vista-rapida-codigo.png) <kbd>Space</kbd> bilan **Tezkor koʻrish** |
| ![3D model](../../docs/capturas/modelo-3d.png) Sichqoncha bilan aylanadigan **3D modellar** | ![Video](../../docs/capturas/video.png) Sichqonchani surib oʻtkaziladigan **video** |
| ![Solishtirish](../../docs/capturas/comparar.png) Ikki papkani solishtirayotgan **ikki panel** | ![Sinxronlash](../../docs/capturas/sincronizar.png) Bir qadamda **sinxronlash** |
| ![Dublikatlar](../../docs/capturas/duplicados.png) Nomi, hajmi va tarkibi boʻyicha **dublikatlar** | ![Disk xaritasi](../../docs/capturas/mapa.png) **Disk bandligi xaritasi** |
| ![Buyruqlar palitrasi](../../docs/capturas/paleta.png) **Buyruqlar palitrasi** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Yorliqlar](../../docs/capturas/atajos.png) **Sozlanadigan yorliqlar** |

## Qanchalik tez

Bitta kompyuterda (Ryzen, NVMe SSD, NVIDIA GT 1030, Windows 11) Windows’ning oʻz mexanizmi bilan solishtirib oʻlchandi.

| Vazifa | Lince Explorer | Windows’ning oʻz mexanizmi |
|---|--:|--:|
| 100 000 faylli papkani ochish, ilova fonda | **112 ms** | |
| 100 000 faylli papkani ochish, sovuq ishga tushirish | **179 ms** | |
| 100 papkadagi 4 KB’li 10 000 ta faylni nusxalash | **2,4 s** | 30 s |
| 100 papkadagi 20 000 ta faylni Savatga yuborish | **9–13 ms** | 3,2 s |
| 2,3 million yozuvli diskda nomi boʻyicha qidirish | **24 ms** | |
| 100 000 faylli papka ochiq boʻlgandagi xotira | **33 MB** | |
| Fonda yashirin holatdagi xotira | **5–18 MB** | |

<details>
<summary><b>Barcha oʻlchovlar va ular qanday olingani</b></summary>

#### Papkani ochish

Ilova ishga tushganidan papka roʻyxati harakatdan toʻxtaguncha boʻlgan vaqt: oyna har 25 ms’da
`PrintWindow` orqali suratga olinadi, “tayyor” esa 500 ms oʻzgarishsiz oraliqdan oldingi soʻnggi oʻzgarish. Qizdirishdan keyingi uch ishga tushirishning medianasi.
Oyna / tayyor / xotira (Vazifalar dispetcheridagi koʻrsatkich). Sovuq ishga tushishda disk indeksi yuklanmaydi.

| Sovuq ishga tushirish | Lince Explorer |
|---|---|
| Boʻsh papka | 124 ms / **151 ms** / **21 MB** |
| 1 000 ta fayl | 120 ms / **154 ms** / **26 MB** |
| 10 000 ta fayl | 123 ms / **162 ms** / **26 MB** |
| 100 000 ta fayl | 123 ms / **179 ms** / **33 MB** |

| Ilova allaqachon fonda ishlayapti | Lince Explorer |
|---|---|
| Boʻsh papka | 90 ms / **103 ms** / **5 MB** |
| 1 000 ta fayl | 94 ms / **107 ms** / **7 MB** |
| 10 000 ta fayl | 90 ms / **105 ms** / **8 MB** |
| 100 000 ta fayl | 98 ms / **112 ms** / **18 MB** |

#### Nusxalash va oʻchirish

- 100 papkadagi 4 KB’li 10 000 ta fayl, navbatma-navbat 8 tur, mediana: Lince Explorer 2,42 s, Windows’ning nusxalash mexanizmi
  (Provodnik foydalanadigan) 29–31 s. Kichik fayllar SSD’larda bir vaqtda 16 tadan, aylanuvchi disklarda bittadan, tarmoq disklarida 4 tadan nusxalanadi.
- 100 papkadagi 20 000 ta fayl Savatga: 9–13 ms, Windows mexanizmi 3,2 s. Fayllar diskdagi
  `$Recycle.Bin` papkasiga Windows foydalanadigan formatning oʻzida koʻchiriladi, shuning uchun ish stolidagi Savat ularni koʻradi va tiklay oladi.

#### Qidiruv

- Indeks bilan butun D: diskida (2,29 million yozuv) nomi boʻyicha: 24 ms. C: diskidagi bitta papka ichida: 8 ms.
- Butun kompyuter boʻylab `fecha:hoy` (bugun), uchta diskning NTFS oʻzgarishlar jurnalidan: 2 s’da 4 494 ta natija.
- Indeksni bevosita NTFS Asosiy fayllar jadvali (MFT)dan qurish: USB qattiq diskida 1,57 million yozuv, 137 s’da.

#### Nega bunchalik tez

- Oʻzining Direct3D 11 oynasi: birinchi kadrni WARP (Windows’ning CPU’dagi renderi, ~10 ms) chizadi, shu paytda videokarta
  boshqa oqimda ishga tushadi va bir soniyadan soʻng ekranda hech narsa oʻzgarmagan holda ishni oʻz zimmasiga oladi.
- Belgilar va fayl turlari diskda keshlanadi, shuning uchun birinchi kadr darhol toʻliq boʻladi.
- Papkalar `GetFileInformationByHandleEx` orqali roʻyxatga olinadi (100 000 ta fayl ~28 ms’da) va oyna oqimida hech qanday disk ishi bajarilmaydi.
- Fon rejimida siz ochgan papka oyna hali yashirin paytida roʻyxatga olinadi va allaqachon chizilgan holda koʻrsatiladi.

</details>

## Nimalar qila oladi

- **Koʻrib chiqish.** Mahkamlash, qayta nomlash va tartibini oʻzgartirish mumkin boʻlgan varaqlar, sichqonchaning yon tugmalari bilan orqaga va oldinga, ikki panel, belgilar, roʻyxat, ustunlar
  va galereya, oldindan koʻrish paneli, rangli teglar, “Bu kompyuter”, Savat va tarmoq papkalari.
- **Qidiruv.** NTFS jurnali orqali yangilanib turadigan disklaringiz nomlari indeksi (Everything kabi), turi, hajmi,
  sanasi, yoʻli, tarkibi va muntazam ifodalar boʻyicha filtrlar hamda yon paneldagi saqlangan qidiruvlar.
- **Fayllar.** Bekor qilish va qaytarish, oldindan koʻrish bilan ommaviy qayta nomlash, soʻrov boʻyicha papka hajmlari, Windows’ning toʻliq kontekst menyusi, boshqa barcha ilovalar bilan
  sudrab tashlash, pauza va ziddiyatlarni hal qilish imkoniyatli nusxalash navbati.
- **Arxivlar.** ZIP, 7z, RAR, tar va ISO papka kabi ochiladi; ZIP, 7z va tar ichidan tahrirlanadi.
- **Vositalar.** Ikki papkani solishtirish va sinxronlash, dublikatlarni topish, disk bandligi xaritasi va Wi-Fi orqali telefonga fayl yuborish hamda undan olish.
- **Windows.** Ixtiyoriy ravishda kontekst menyusida “Lince’da ochish”, <kbd>Win</kbd>+<kbd>E</kbd> va barcha papkalarni Lince
  Explorer’da ochish. Faqat `HKEY_CURRENT_USER`ga tegadi va Sozlamalardan bekor qilinadi.
- **Fon rejimi.** Oynani yopganda u juda kam xotira bilan yashirin holda qoladi, shuning uchun deyarli bir zumda qayta ochiladi.

<details>
<summary><b>Klaviatura</b></summary>

Har bir yorliqni Sozlamalar › Yorliqlar boʻlimida oʻzgartirish mumkin.

| Tugmalar | Nima qiladi |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> yoki <kbd>F1</kbd> | Buyruqlar palitrasi (istalgan ilovadan <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Qidiruv / kengaytirilgan qidiruv |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Papkaga oʻtish |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Yangi varaq / varaqni yopish |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Belgilar, roʻyxat, ustunlar, galereya |
| <kbd>Space</kbd> | Tezkor koʻrish |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Ikki panel / tomonni almashtirish |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Solishtirish / ikkala tomonni sinxronlash |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Boshqa tomonga nusxalash / koʻchirish |
| <kbd>F2</kbd> | Qayta nomlash (bir nechtasi tanlangan boʻlsa: ommaviy qayta nomlash) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | Savatga / butunlay oʻchirish |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Bekor qilish / qaytarish |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Papka hajmlari / disk bandligi xaritasi |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Yashirin elementlarni koʻrsatish |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Sozlamalar |

</details>

## Oʻrnatish

**Oʻrnatuvchi:** [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) faylini (yoki ARM’dagi Windows uchun
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) faylini) yuklab oling va ishga tushiring. U faqat sizning foydalanuvchingiz uchun oʻrnatiladi,
shuning uchun administrator huquqlarini soʻramaydi (xohlasangiz, "barcha foydalanuvchilar" variantini tanlashingiz mumkin), Lince Explorer’ni
Start menyusiga qoʻshadi va Windows bilan integratsiyani tanlash imkonini beradi: oʻng tugma menyusida "Open in Lince", Win+E va papkalarni
standart tarzda ochish. Uni boshqa ilovalar kabi **Sozlamalar → Ilovalar** orqali oʻchirishingiz mumkin.

**Portativ:** [portativ zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip) faylini
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)) yuklab oling, istalgan joyga chiqaring va `lince.exe` faylini oching.

Windows 10 yoki 11 kerak. Sozlamalar `%APPDATA%\Lince` ichida, qidiruv indeksi va keshlar `%LOCALAPPDATA%\Lince` ichida saqlanadi.

Lince Explorer faqat Windows’da ishlaydi: u Direct3D 11, Windows qobigʻi, NTFS jurnali va Asosiy fayllar jadvali, Media Foundation
hamda Savat ustiga qurilgan.

<a id="build-from-source"></a>

### Manba koddan yigʻish

Sizga [Rust](https://rustup.rs) 1.100 yoki undan yangirogʻi va Visual Studio C++ yigʻish vositalari (Rustning MSVC asboblar toʻplami ular yordamida bogʻlaydi) kerak.

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Oʻrnatuvchini yigʻish uchun [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 yoki undan yangirogʻini oʻrnating va quyidagini ishga tushiring:
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (natija `dist\` papkasiga tushadi).

`v0.2.0` kabi teg yuborilganda [GitHub Actions](../../.github/workflows/release.yml) testlarni ishga tushiradi, x64 va ARM64 uchun yigʻadi va
oʻrnatuvchilar hamda portativ zip fayllarni relizga biriktiradi.

<details>
<summary><b>Loyiha tuzilmasi</b></summary>

| Papka | Ichida nima bor |
|---|---|
| `src/gfx` | Oyna: winit, egui-winit va Direct3D 11 renderi |
| `src/app` | Siz koʻradigan hamma narsa: varaqlar, koʻrinishlar, oldindan koʻrish, palitra, sozlamalar, ikki panel, sinxronlash, dublikatlar |
| `src/search` | Disk indeksi, NTFS jurnali va diskni aylanib chiqib qidirish |
| `src/archive` | ZIP, 7z, RAR, tar va ISO: roʻyxatga olish, oʻqish, chiqarish, tahrirlash |
| `src/win` | Windows bilan muloqot qiladigan hamma narsa: roʻyxatga olish, belgilar, qobiq menyusi, Savat, video, PDF, shriftlar, 3D |
| `src/core` | Testli sof mantiq: tabiiy saralash, soʻrovlar, formatlar, qatorlar farqi |
| `vendor/egui-winit` | AltGr matn kirita olishi uchun bir qatorlik tuzatishga ega egui-winit |

Batafsil maʼlumot (ispan tilida): [imkoniyatlar](../../docs/FUNCIONES.md), [arxitektura](../../docs/ARQUITECTURA.md), [unumdorlik](../../docs/RENDIMIENTO.md).

</details>

## Hissa qoʻshish

Xatolik haqidagi xabarlar, gʻoyalar va pull request’lar mamnuniyat bilan qabul qilinadi: [CONTRIBUTING.md](../../CONTRIBUTING.md) ga qarang. Xavfsizlik muammolari haqida
[SECURITY.md](../../SECURITY.md) da tasvirlanganidek, maxfiy tarzda xabar bering.

## Minnatdorchilik

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  va `Cargo.toml` dagi boshqa crate’lar.
- RAR arxivlari [rarchive](https://crates.io/crates/rarchive) (MIT) yordamida oʻqiladi — bu Rust tilida yozilgan RAR oʻquvchisi.
- Fayl turi belgilari [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT) dan olingan.

## Litsenziya

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Lince Explorer nomi, logotipi va belgisi `docs/marca/` va `assets/` papkalarida joylashgan.
