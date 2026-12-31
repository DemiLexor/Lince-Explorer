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
  <b>Polski</b> ·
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

<img alt="Lince Explorer: otwartoźródłowy menedżer plików dla Windows napisany w Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Menedżer plików dla Windows, który nigdy nie czeka na dysk.</b><br>
  Błyskawiczne wyszukiwanie, karty, dwa panele, archiwa otwierane jak foldery i podgląd pod klawiszem <kbd>Space</kbd>.<br>
  Wygląda jak Finder z macOS. Napisany od zera w Rust. Otwarty kod źródłowy.
</p>

<p align="center"><sub>Opracowane przez <b>CloudBird Technologies</b> · Autor: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>na otwarcie folderu ze 100 000 plików<br><sub>0,18 s przy zimnym starcie</sub></td>
    <td align="center" width="25%"><h3>12×</h3>szybsze kopiowanie 10 000 małych plików<br><sub>2,4 s, mechanizm Windows: 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>na przeniesienie 20 000 plików do Kosza<br><sub>mechanizm Windows: 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>na wyszukanie po nazwie wśród 2,3 miliona plików<br><sub>własny indeks Twoich dysków</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Najnowsza wersja" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Pobrania" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 i 11, x64 i ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Napisany w Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licencja MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Pobierz dla Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Pobierz dla Windows na ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Zbuduj ze źródeł" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Instalator dla Windows 10 i 11, bez uprawnień administratora. Wolisz bez instalacji? Pobierz <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">przenośny plik zip</a>.</sub>
</p>

> [!NOTE]
> **Na razie interfejs jest po hiszpańsku.** Tłumaczenia samej aplikacji są w planach; ta strona jest dostępna w 23 językach.
> Przy pierwszym uruchomieniu Windows SmartScreen może wyświetlić komunikat „System Windows ochronił ten komputer”, bo aplikacja nie ma jeszcze podpisu cyfrowego: kliknij
> **Więcej informacji**, a potem **Uruchom mimo to**.

## Co nowego w 0.1.0

Pierwsze publiczne wydanie:

- **Błyskawiczne wyszukiwanie** na całych dyskach dzięki własnemu indeksowi nazw, aktualizowanemu na bieżąco z dziennika zmian NTFS, do tego filtry (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, wyrażenia regularne `re:`) i zapisane wyszukiwania.
- **Cztery widoki**: ikony z miniaturami, lista, kolumny i galeria, a do tego karty, pasek boczny, kolorowe tagi oraz tryb jasny lub ciemny.
- **Podgląd** w panelu bocznym i Szybki podgląd pod klawiszem <kbd>Space</kbd>: zdjęcia, wideo i audio z dźwiękiem, PDF, Word, Excel i PowerPoint, **kod z kolorowaniem składni**, **czcionki** bez instalowania i **modele 3D** (STL i OBJ), które obracają się za ruchem myszy.
- **Archiwa jak foldery**: ZIP, 7z, RAR, tar i ISO. ZIP, 7z i tar można edytować od środka; można tworzyć ZIP lub 7z z hasłem AES-256.
- **Dwa panele** do porównywania dwóch folderów i **synchronizowania ich jednym krokiem** (w jedną stronę, w drugą, w obie lub lustrzanie).
- **Kolejka kopiowania** z pauzą, prędkością i obsługą konfliktów oraz **cofanie** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) niemal wszystkiego.
- **Wyszukiwarka duplikatów**, **mapa zajętości dysku** i **przesyłanie plików na telefon i z telefonu** przez sieć lokalną za pomocą kodu QR.
- **Każdy skrót klawiszowy można zmienić**, a czytniki ekranu (Narrator, NVDA) potrafią odczytać interfejs.

Pełna lista jest w pliku [CHANGELOG.md](../../CHANGELOG.md).

## Zrzuty ekranu

| | |
|---|---|
| ![Lista z podglądem](../../docs/capturas/principal.png) **Lista** z panelem podglądu | ![Ikony z miniaturami](../../docs/capturas/iconos.png) **Ikony** z miniaturami |
| ![Galeria](../../docs/capturas/galeria.png) **Galeria**: duży podgląd i pasek miniatur | ![Kolumny](../../docs/capturas/columnas.png) **Kolumny**, jak w Finderze |
| ![Tryb ciemny z kodem](../../docs/capturas/oscuro-codigo.png) **Tryb ciemny** i kolorowany kod | ![Szybki podgląd](../../docs/capturas/vista-rapida-codigo.png) **Szybki podgląd** pod <kbd>Space</kbd> |
| ![Model 3D](../../docs/capturas/modelo-3d.png) **Modele 3D** obracane myszą | ![Wideo](../../docs/capturas/video.png) **Wideo** przewijane ruchem myszy |
| ![Porównanie](../../docs/capturas/comparar.png) **Dwa panele** porównujące dwa foldery | ![Synchronizacja](../../docs/capturas/sincronizar.png) **Synchronizacja** jednym krokiem |
| ![Duplikaty](../../docs/capturas/duplicados.png) **Duplikaty** według nazwy, rozmiaru i zawartości | ![Mapa dysku](../../docs/capturas/mapa.png) **Mapa zajętości dysku** |
| ![Paleta poleceń](../../docs/capturas/paleta.png) **Paleta poleceń** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Skróty](../../docs/capturas/atajos.png) **Konfigurowalne skróty** |

## Jak szybko

Pomiary na jednym komputerze (Ryzen, dysk SSD NVMe, NVIDIA GT 1030, Windows 11), w porównaniu z mechanizmem samego Windows.

| Zadanie | Lince Explorer | Mechanizm Windows |
|---|--:|--:|
| Otwarcie folderu ze 100 000 plików, aplikacja w tle | **112 ms** | |
| Otwarcie folderu ze 100 000 plików, zimny start | **179 ms** | |
| Kopiowanie 10 000 plików po 4 KB w 100 folderach | **2,4 s** | 30 s |
| Przeniesienie do Kosza 20 000 plików ze 100 folderów | **9–13 ms** | 3,2 s |
| Wyszukiwanie po nazwie na dysku z 2,3 miliona wpisów | **24 ms** | |
| Pamięć z otwartym folderem ze 100 000 plików | **33 MB** | |
| Pamięć w ukryciu w tle | **5–18 MB** | |

<details>
<summary><b>Wszystkie pomiary i sposób ich wykonania</b></summary>

#### Otwieranie folderu

Czas od uruchomienia aplikacji do chwili, gdy lista folderu przestaje się zmieniać: okno jest przechwytywane przez
`PrintWindow` co 25 ms, a „gotowe” to ostatnia zmiana przed 500 ms bez zmian. Mediana z trzech przebiegów po rozgrzewce.
Okno / gotowe / pamięć (wartość z Menedżera zadań). Indeks dysków nie jest wczytywany przy zimnym starcie.

| Zimny start | Lince Explorer |
|---|---|
| Pusty folder | 124 ms / **151 ms** / **21 MB** |
| 1000 plików | 120 ms / **154 ms** / **26 MB** |
| 10 000 plików | 123 ms / **162 ms** / **26 MB** |
| 100 000 plików | 123 ms / **179 ms** / **33 MB** |

| Aplikacja już działa w tle | Lince Explorer |
|---|---|
| Pusty folder | 90 ms / **103 ms** / **5 MB** |
| 1000 plików | 94 ms / **107 ms** / **7 MB** |
| 10 000 plików | 90 ms / **105 ms** / **8 MB** |
| 100 000 plików | 98 ms / **112 ms** / **18 MB** |

#### Kopiowanie i usuwanie

- 10 000 plików po 4 KB w 100 folderach, 8 naprzemiennych rund, mediana: Lince Explorer 2,42 s, mechanizm kopiowania Windows
  (ten, którego używa Eksplorator plików) 29–31 s. Małe pliki są kopiowane po 16 naraz na dyskach SSD, po jednym na dyskach talerzowych i po 4 na dyskach sieciowych.
- 20 000 plików ze 100 folderów do Kosza: 9–13 ms, mechanizm Windows 3,2 s. Pliki trafiają do folderu
  `$Recycle.Bin` na dysku w tym samym formacie, którego używa Windows, więc Kosz na pulpicie je widzi i może je przywrócić.

#### Wyszukiwanie

- Po nazwie na całym dysku D: (2,29 miliona wpisów) z indeksem: 24 ms. W obrębie jednego folderu na C:: 8 ms.
- `fecha:hoy` (dzisiaj) na całym komputerze, z dzienników zmian NTFS trzech dysków: 4494 wyniki w 2 s.
- Budowa indeksu bezpośrednio z głównej tabeli plików NTFS (MFT): 1,57 miliona wpisów na dysku twardym USB w 137 s.

#### Skąd ta szybkość

- Własne okno na Direct3D 11: pierwszą klatkę rysuje WARP (programowy renderer Windows działający na CPU, ~10 ms), a w tym czasie karta graficzna startuje
  w innym wątku i sekundę później przejmuje rysowanie, bez żadnej zmiany na ekranie.
- Ikony i typy plików są buforowane na dysku, więc pierwsza klatka jest od razu kompletna.
- Zawartość folderów jest odczytywana przez `GetFileInformationByHandleEx` (100 000 plików w ~28 ms), a żadna praca na dysku nie odbywa się w wątku okna.
- W tle otwierany folder jest wczytywany, gdy okno jest jeszcze ukryte, i pokazuje się już narysowany.

</details>

## Co potrafi

- **Przeglądanie.** Karty, które można przypinać, zmieniać im nazwy i kolejność, wstecz i dalej bocznymi przyciskami myszy, dwa panele, ikony, lista, kolumny
  i galeria, panel podglądu, kolorowe tagi, „Ten komputer”, Kosz i udziały sieciowe.
- **Wyszukiwanie.** Indeks nazw na Twoich dyskach (jak w Everything), aktualizowany z dziennika NTFS, z filtrami według typu, rozmiaru,
  daty, ścieżki, zawartości i wyrażeń regularnych, oraz zapisane wyszukiwania na pasku bocznym.
- **Pliki.** Cofnij i ponów, masowa zmiana nazw z podglądem, rozmiary folderów na żądanie, pełne menu kontekstowe Windows, przeciąganie i upuszczanie
  z każdą inną aplikacją oraz kolejka kopiowania z pauzą i obsługą konfliktów.
- **Archiwa.** ZIP, 7z, RAR, tar i ISO otwierają się jak foldery; ZIP, 7z i tar można edytować od środka.
- **Narzędzia.** Porównywanie i synchronizacja dwóch folderów, wyszukiwanie duplikatów, mapa zajętości dysku i przesyłanie plików na telefon i z telefonu przez Wi-Fi.
- **Windows.** Opcjonalnie: „Otwórz w Lince” w menu kontekstowym, <kbd>Win</kbd>+<kbd>E</kbd> i otwieranie każdego folderu w Lince
  Explorer. Zmienia tylko `HKEY_CURRENT_USER`, a wszystko można cofnąć w Ustawieniach.
- **Praca w tle.** Zamknięcie okna tylko je ukrywa, przy bardzo małym zużyciu pamięci, więc otwiera się ponownie niemal natychmiast.

<details>
<summary><b>Klawiatura</b></summary>

Każdy skrót można zmienić w Ustawienia › Skróty.

| Klawisze | Działanie |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> lub <kbd>F1</kbd> | Paleta poleceń (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> z dowolnej aplikacji) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Wyszukiwanie / wyszukiwanie zaawansowane |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Przejdź do folderu |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Nowa karta / zamknij kartę |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Ikony, lista, kolumny, galeria |
| <kbd>Space</kbd> | Szybki podgląd |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Dwa panele / zmiana strony |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Porównaj / synchronizuj obie strony |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Kopiuj / przenieś na drugą stronę |
| <kbd>F2</kbd> | Zmień nazwę (przy kilku zaznaczonych: masowa zmiana nazw) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | Do Kosza / usuń trwale |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Cofnij / ponów |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Rozmiary folderów / mapa zajętości dysku |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Pokaż ukryte elementy |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Ustawienia |

</details>

## Instalacja

**Instalator:** pobierz [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (lub
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) dla Windows na ARM) i uruchom go. Instaluje aplikację tylko dla Twojego konta, więc nie prosi
o uprawnienia administratora (zamiast tego możesz wybrać „wszystkich użytkowników”), dodaje Lince Explorer do menu Start i pozwala
wybrać integrację z Windows: "Open in Lince" w menu kontekstowym, Win+E i domyślne otwieranie folderów.
Odinstalujesz go w **Ustawienia → Aplikacje**, jak każdą inną aplikację.

**Wersja przenośna:** pobierz [przenośny plik zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), rozpakuj w dowolnym miejscu i uruchom `lince.exe`.

Wymaga Windows 10 lub 11. Ustawienia są w `%APPDATA%\Lince`, a indeks wyszukiwania i pamięć podręczna w `%LOCALAPPDATA%\Lince`.

Lince Explorer działa tylko w Windows: opiera się na Direct3D 11, powłoce Windows, dzienniku NTFS i głównej tabeli plików (MFT), Media Foundation
oraz Koszu.

<a id="build-from-source"></a>

### Budowanie ze źródeł

Potrzebujesz [Rust](https://rustup.rs) w wersji 1.100 lub nowszej oraz narzędzi kompilacji Visual Studio C++ (używa ich do linkowania toolchain MSVC Rusta).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Aby zbudować instalator, zainstaluj [Inno Setup](https://jrsoftware.org/isinfo.php) w wersji 6.7 lub nowszej i uruchom
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (wynik trafi do `dist\`).

Wypchnięcie tagu, np. `v0.2.0`, sprawia, że [GitHub Actions](../../.github/workflows/release.yml) uruchamia testy, buduje wersje x64 i ARM64 i dołącza
instalatory oraz przenośne pliki zip do wydania.

<details>
<summary><b>Struktura projektu</b></summary>

| Folder | Zawartość |
|---|---|
| `src/gfx` | Okno: winit, egui-winit i renderer Direct3D 11 |
| `src/app` | Wszystko, co widać: karty, widoki, podgląd, paleta, ustawienia, dwa panele, synchronizacja, duplikaty |
| `src/search` | Indeks dysków, dziennik NTFS i wyszukiwanie przez przeglądanie dysku |
| `src/archive` | ZIP, 7z, RAR, tar i ISO: listowanie, odczyt, rozpakowywanie, edycja |
| `src/win` | Wszystko, co rozmawia z Windows: listowanie, ikony, menu powłoki, Kosz, wideo, PDF, czcionki, 3D |
| `src/core` | Czysta logika z testami: sortowanie naturalne, zapytania, formaty, różnice wierszy |
| `vendor/egui-winit` | egui-winit z jednowierszową poprawką, dzięki której AltGr wpisuje tekst |

Więcej szczegółów (po hiszpańsku): [funkcje](../../docs/FUNCIONES.md), [architektura](../../docs/ARQUITECTURA.md), [wydajność](../../docs/RENDIMIENTO.md).

</details>

## Współtworzenie

Zgłoszenia błędów, pomysły i pull requesty są mile widziane: zobacz [CONTRIBUTING.md](../../CONTRIBUTING.md). Problemy z bezpieczeństwem zgłaszaj prywatnie,
zgodnie z opisem w [SECURITY.md](../../SECURITY.md).

## Podziękowania

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  i pozostałe crate'y z `Cargo.toml`.
- Archiwa RAR są odczytywane za pomocą [rarchive](https://crates.io/crates/rarchive) (MIT), czytnika RAR napisanego w Ruście.
- Ikony typów plików pochodzą z [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Licencja

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Nazwa, logo i ikona Lince Explorer znajdują się w `docs/marca/` i `assets/`.
