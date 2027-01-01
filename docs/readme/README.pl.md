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

## Co nowego w 0.1.13

- **Lince Mini**: naciśnij <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> w dowolnej aplikacji, znajdź plik i przeciągnij go prosto do Premiere, Blender lub swojego edytora kodu.
- **Akcje dopasowane do zaznaczenia**: obrazy (konwersja, zmiana rozmiaru, kompresja, metadane, porównanie), archiwa (podgląd zawartości, wypakuj tutaj, sprawdź) i projekty kodu (terminal, edytor, stan i zmiany Git).
- **Tożsamość folderów**: nadaj folderowi własny kolor, plakietkę, ikonę i tło.

Pełna lista jest w pliku [CHANGELOG.md](../../CHANGELOG.md).

## Funkcje

### Wygląda i działa jak Windows 11

Karty są na samej górze, pasek narzędzi zajmuje całą szerokość okna, a na pasku bocznym są ulubione, dyski (z paskiem pokazującym, jak bardzo są zapełnione), sieć i kolorowe tagi. Tryb jasny, tryb ciemny albo taki, jakiego używa Windows.

**Pasek adresu.** Kliknij nazwę folderu (lub naciśnij <kbd>Ctrl</kbd>+<kbd>L</kbd>) i wpisz ścieżkę. Rozwija się lista ostatnio używanych folderów, a w trakcie pisania pasek podpowiada pasujące podfoldery: <kbd>↑</kbd>/<kbd>↓</kbd>, aby wybrać, <kbd>Tab</kbd>, aby uzupełnić, <kbd>Enter</kbd>, aby przejść. Przyjmuje też `%VARIABLES%`, ścieżki sieciowe i polecenia takie jak `cmd` czy `code .`.

![Pasek adresu z ostatnio używanymi folderami i podpowiedziami](../capturas/barra-direcciones.png)

**Pasek poleceń.** Nowy folder lub dokument tekstowy, wytnij, kopiuj, wklej, zmień nazwę, udostępnij i usuń, a do tego menu **Sortuj** i **Widok**. Zaznaczone elementy dodają własne akcje, jak w Windows: *Ustaw jako tło pulpitu* i *Obróć w lewo/w prawo* dla obrazów, *Wyodrębnij wszystkie* dla archiwów.

![Pasek poleceń z menu Sortuj](../capturas/barra-comandos.png)

### Cztery sposoby wyświetlania folderu

**Lista** z kolumnami, które można sortować i których szerokość można zmieniać, oraz panelem szczegółów po prawej.

![Widok listy z panelem szczegółów](../capturas/principal.png)

**Ikony** z prawdziwymi miniaturami: zdjęcia, filmy, PDF, dokumenty Office i modele 3D. Każdy plik zachowuje swoją zwykłą ikonę lub miniaturę, z małym znaczkiem w rogu, który od razu pokazuje jego typ (ponad 1100 rozszerzeń, w stylu Material Icon Theme).

![Ikony z miniaturami i znaczkami typu pliku](../capturas/iconos.png)

**Rozmiary ikon jak w Windows**: bardzo duże, duże, średnie i małe, z menu Widok, albo dowolny rozmiar pośredni za pomocą <kbd>Ctrl</kbd> + kółka myszy lub suwaka na pasku stanu.

![Bardzo duże ikony i menu Widok](../capturas/tamanos-iconos.png)

**Kolumny**, jak w Finderze z macOS: każdy folder otwiera się w kolejnej kolumnie, a ostatnia pokazuje podgląd pliku.

![Widok kolumn z podglądem pliku JSON](../capturas/columnas.png)

**Galeria**: duży podgląd u góry i pasek miniatur pod spodem, by przeglądać zdjęcia klawiszami <kbd>←</kbd> i <kbd>→</kbd>.

![Widok galerii](../capturas/galeria.png)

### Podgląd niemal wszystkiego bez otwierania innej aplikacji

Panel szczegółów pokazuje plik, a <kbd>Space</kbd> otwiera go w dużym oknie (Szybki podgląd). Nie trzeba instalować żadnego innego programu.

**Modele 3D** (glTF/GLB, FBX, 3MF, STL i OBJ) obracają się, gdy przesuwasz nad nimi mysz. Pliki 3MF z Bambu Studio, PrusaSlicer lub Cura pokazują zapisany w nich obraz.

![Model 3D w panelu szczegółów](../capturas/modelo-3d.png)

**PDF** ze wszystkimi stronami, a także Word, Excel i PowerPoint.

![PDF w panelu szczegółów](../capturas/pdf.png)

**Wideo i audio** odtwarzają się z dźwiękiem; w widoku ikon przesuwanie myszy nad filmem przewija go, jak na YouTube.

![Wideo w panelu szczegółów](../capturas/video.png)

**Kod z kolorowaniem składni** (około 30 języków) i tekst, w panelu lub pod klawiszem <kbd>Space</kbd>.

![Szybki podgląd pliku JavaScript](../capturas/vista-rapida-codigo.png)

**Czcionki** bez instalowania, z nazwą i autorem.

![Podgląd czcionki](../capturas/fuente.png)

### Archiwa otwierają się jak foldery

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) i ISO otwierają się dwuklikiem i przegląda się je jak każdy folder, z miniaturami i podglądem w środku. ZIP, 7z i tar można zmieniać od środka: wklejać, zmieniać nazwy, usuwać lub dodawać foldery. Archiwa z hasłem pytają o nie tylko raz.

![Wnętrze archiwum ZIP z miniaturami](../capturas/zip.png)

RAR jest odczytywany przez czytnik napisany w Rust; WinRAR nie jest potrzebny.

![Wnętrze archiwum RAR z podglądem kodu](../capturas/rar.png)

**Kompresja** do ZIP lub 7z, z opcjonalnym hasłem AES-256.

![Kompresja trzech zdjęć](../capturas/comprimir.png)

### Wyszukiwanie

**Błyskawiczne wyszukiwanie** na całych dyskach: Lince prowadzi własny indeks nazw plików (jak Everything) i aktualizuje go z dziennika zmian NTFS. Szukaj w bieżącym folderze, w jego podfolderach lub wszędzie.

![Wyniki wyszukiwania](../capturas/buscar.png)

**Wyszukiwanie zaawansowane** przyciskiem filtra w polu wyszukiwania (lub <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>): typ, rozmiar, data, ścieżka, tekst wewnątrz plików i wyrażenia regularne, jako klikane etykiety lub wpisywane słowa (`tipo:imagen tamaño:>60kb`). Zapisane wyszukiwanie zostaje na pasku bocznym.

![Wyszukiwanie zaawansowane z filtrami](../capturas/busqueda-avanzada.png)

### Narzędzia

Wszystko jest pod ręką w menu **Narzędzia** (klucz francuski), a przy każdym narzędziu jest linijka opisująca, co robi.

![Menu Narzędzia](../capturas/herramientas.png)

**Dwa panele i porównywanie.** Dwa foldery obok siebie (<kbd>Ctrl</kbd>+<kbd>D</kbd>), by kopiować lub przenosić między nimi. *Porównaj* zaznacza to, co jest tylko po jednej stronie albo się różni.

![Porównywanie dwóch folderów](../capturas/comparar.png)

**Synchronizacja** jednym krokiem: z lewej na prawą, z prawej na lewą, w obie strony lub lustrzanie. Przed wykonaniem pokazuje, co zostanie skopiowane.

![Synchronizacja dwóch folderów](../capturas/sincronizar.png)

**Wyszukiwarka duplikatów**: pliki o tej samej nazwie, rozmiarze i zawartości, pogrupowane według miejsca, które można odzyskać. Zachowaj najstarszą lub najnowszą kopię, a resztę wyślij do Kosza.

![Duplikaty](../capturas/duplicados.png)

**Mapa zajętości dysku**: prostokąty tak duże jak zajmowane miejsce, pokolorowane według typu, z legendą. Kliknij folder, aby do niego wejść.

![Mapa zajętości dysku](../capturas/mapa.png)

**Rozmiary folderów** na żądanie w widoku listy (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![Rozmiary folderów na liście](../capturas/tamanos-carpetas.png)

**Telefon przez Wi-Fi.** Zeskanuj kod QR telefonem i wyślij zdjęcia oraz filmy na komputer albo wybierz pliki na komputerze, by pobrać je na telefon. Nic nie przechodzi przez internet, a na telefonie nie trzeba żadnej aplikacji.

![Odbieranie plików z telefonu](../capturas/telefono.png)

**Kolorowe tagi** dla dowolnego pliku lub folderu, widoczne na pasku bocznym, by zobaczyć wszystkie pliki z danym tagiem.

![Kolorowe tagi](../capturas/etiquetas.png)

**Masowa zmiana nazw** (<kbd>F2</kbd> przy kilku zaznaczonych plikach): znajdź i zamień, dodaj przed lub po, numeruj, z podglądem każdej nowej nazwy.

![Masowa zmiana nazw](../capturas/renombrar.png)

### Porządkowanie i ochrona

**Porządkuj** (pasek poleceń, obok Sortuj i Widok): tworzy po jednym folderze na każdy typ pliku i przenosi do nich luźne pliki, według rozszerzenia (`pdf`, `html`, `jpg`…) lub rodzaju (Obrazy, Dokumenty, Wideo, Kod, Modele 3D…). Każdy folder widzisz, zanim cokolwiek zostanie przeniesione, pliki, które wciąż się pobierają lub są otwarte, zostają na miejscu, a <kbd>Ctrl</kbd>+<kbd>Z</kbd> przywraca wszystko.

![Porządkowanie folderu według typu pliku](../capturas/organizar.png)

**Półka** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd> lub przeciągnij na nią pliki): tacka na pliki z różnych folderów. Potem skopiuj lub przenieś je wszystkie do folderu, w którym jesteś, albo przeciągnij je razem do dowolnej aplikacji.

![Półka z plikami z kilku folderów](../capturas/estante.png)

**Reguły automatyczne**: „wszystko, co trafi do Pobranych, jeśli to PDF, idzie do Dokumenty\PDF\\{año}”. Każdy plik jest przenoszony po zakończeniu pobierania, gdy Lince jest otwarty lub działa w tle; reguła może też kopiować zamiast przenosić, dopasowywać część nazwy i zostać zastosowana do tego, co już jest w folderze. Każde przeniesienie można cofnąć.

![Reguły automatyczne](../capturas/reglas.png)

**Szyfrowany sejf** (Nowy › Szyfrowany sejf): folder chroniony hasłem, który otwiera się jak każdy inny, z podglądem, przeciąganiem i upuszczaniem oraz zmianą nazw w środku. Po zamknięciu jego zawartość, a nawet nazwy plików są zaszyfrowane (AES-256). Zamyka się sam, gdy Lince przechodzi w tło, a pliki otwarte z sejfu są usuwane z folderu tymczasowego. To standardowy plik 7z, więc po podaniu hasła otworzy go też 7-Zip.

![Wnętrze otwartego sejfu](../capturas/boveda.png)

**Poprzednie wersje** pliku (prawy przycisk myszy › Poprzednie wersje): kopie, które Windows już przechowuje, z Historii plików i migawek woluminu. Otwórz jedną, zapisz ją obok pliku lub przywróć (bieżąca trafia do Kosza). Jeśli Windows nie przechowuje kopii, Lince wyjaśnia, jak włączyć Historię plików.

![Poprzednie wersje pliku](../capturas/versiones.png)

### Lince Mini

Naciśnij <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>, gdy montujesz wideo, modelujesz w programie Blender lub piszesz kod: obok kursora myszy pojawi się małe okno Lince, nad wszystkimi innymi. Pisz, aby znaleźć plik (albo przeglądaj z półki, ostatnich folderów i miejsc), i przeciągnij go prosto do aplikacji, której używałeś. Bez przełączania okien, bez pełnego eksploratora, bez utraty skupienia. <kbd>Ctrl</kbd>+kliknięcie wybiera kilka plików do przeciągnięcia razem, <kbd>Enter</kbd> otwiera, <kbd>Ctrl</kbd>+<kbd>Enter</kbd> pokazuje plik w pełnym Lince, a <kbd>Esc</kbd> lub kliknięcie w dowolnym innym miejscu przywraca wszystko do poprzedniego stanu.

![Lince Mini](../capturas/mini.png)

### Akcje dopasowane do zaznaczenia

Prawy przycisk myszy (lub przycisk, który pojawia się na pasku poleceń) wyświetla na górze to, co ma sens dla zaznaczenia, bez podmenu i bez opcji, które nie pasują:

- **Obrazy**: konwersja do PNG, JPG, WebP, BMP, TIFF lub GIF; zmiana rozmiaru procentowo lub do maksymalnego rozmiaru; kompresja jako JPG; edycja tytułu, autorów, tagów, komentarzy i oceny; usuwanie danych aparatu, GPS i innych metadanych bez ponownej kompresji; porównanie dwóch obok siebie. Zawsze powstaje nowy plik obok oryginału, a <kbd>Ctrl</kbd>+<kbd>Z</kbd> go usuwa.
- **Archiwa**: podgląd zawartości, wypakowanie tutaj (bez dodatkowego folderu), wypakowanie do folderu i sprawdzenie, czy nic nie jest uszkodzone.
- **Projekty kodu** (Rust, Node.js, Python, .NET, Go, Unity… lub dowolne repozytorium Git): otwarcie terminala, otwarcie folderu w VS Code, Cursor, VSCodium lub Zed, podgląd stanu Git (gałąź, zmienione pliki, ostatni commit) i zmian, w kolorach.

![Akcje dla obrazów na pasku poleceń](../capturas/acciones-imagen.png)

![Zmiana rozmiaru trzech zdjęć naraz](../capturas/redimensionar.png)

![Akcje dla archiwów](../capturas/acciones-zip.png)

![Zmiany Git w projekcie](../capturas/git.png)

### Twoje foldery, po Twojemu

**Dostosuj folder** (prawy przycisk myszy na folderze): kolor, plakietka (obrazy, muzyka, kod, Git, Blender, kłódka…), własny obraz jako ikona oraz kolor lub obraz jako tło po otwarciu. Lince przechowuje to sam, więc działa na każdym dysku, nie zmienia folderu ani jego `desktop.ini` i podąża za folderem, gdy zmienisz jego nazwę.

![Foldery z własnymi kolorami i plakietkami](../capturas/identidad.png)

![Dostosuj folder](../capturas/personalizar.png)

![Folder z własnym tłem](../capturas/fondo.png)

### Wszystkie polecenia i skróty

**Paleta poleceń** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): wpisz, co chcesz zrobić.

![Paleta poleceń](../capturas/paleta.png)

**Ustawienia**: wygląd, przyciski okna po prawej lub po lewej, ikony plików, domyślny widok, wyszukiwanie, telefon i integracja z Windows.

![Ustawienia](../capturas/ajustes.png)

**Każdy skrót klawiszowy można zmienić**, a jedno polecenie może mieć ich kilka.

![Skróty klawiszowe](../capturas/atajos.png)

### Tryb ciemny

![Tryb ciemny](../capturas/oscuro.png)

### A także

- **Cofnij i ponów** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) dla kopiowania, przenoszenia, zmiany nazwy, usuwania, nowych folderów i archiwów.
- **Kolejka kopiowania** z pauzą, prędkością i obsługą konfliktów.
- **Karty**, które można przypinać, zmieniać im nazwy i kolejność, oraz wstecz i dalej bocznymi przyciskami myszy.
- **Sieć**: komputery w Twojej sieci i udostępnione foldery albo połączenie z `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Pełne menu kontekstowe Windows** (7-Zip, Git, antywirus, „Wyślij do”…) oraz przeciąganie i upuszczanie z każdą inną aplikacją.
- **Integracja z Windows** (opcjonalna): „Otwórz w Lince” w menu kontekstowym, <kbd>Win</kbd>+<kbd>E</kbd> i otwieranie każdego folderu w Lince Explorer. Zmienia tylko `HKEY_CURRENT_USER`, a wszystko można cofnąć w Ustawieniach.
- **Zawsze gotowy**: zamknięcie okna tylko je ukrywa, przy bardzo małym zużyciu pamięci, więc otwiera się ponownie niemal natychmiast.
- **Czytniki ekranu** (Narrator, NVDA) potrafią odczytać interfejs.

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

## Klawiatura

<details>
<summary><b>Pokaż wszystkie skróty</b></summary>

Każdy skrót można zmienić w Ustawienia › Skróty.

| Klawisze | Działanie |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> lub <kbd>F1</kbd> | Paleta poleceń |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Lince Mini, z dowolnej aplikacji |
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
