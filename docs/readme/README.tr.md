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
  <b>Türkçe</b> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: Windows için Rust ile yazılmış açık kaynaklı bir dosya gezgini" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Diski asla beklemeyen bir Windows dosya gezgini.</b><br>
  Anında arama, sekmeler, çift panel, klasör gibi açılan arşivler ve <kbd>Space</kbd> ile önizleme.<br>
  macOS Finder'a benzer. Rust ile sıfırdan yazıldı. Açık kaynak.
</p>

<p align="center"><sub>Geliştiren: <b>CloudBird Technologies</b> · Yapan: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 sn</h3>100.000 dosyalık bir klasörü açmak için<br><sub>soğuk başlatmada 0,18 sn</sub></td>
    <td align="center" width="25%"><h3>12×</h3>daha hızlı 10.000 küçük dosya kopyalama<br><sub>2,4 sn, Windows'un kendi motoru: 30 sn</sub></td>
    <td align="center" width="25%"><h3>0,01 sn</h3>20.000 dosyayı Geri Dönüşüm Kutusu'na göndermek için<br><sub>Windows'un kendi motoru: 3,2 sn</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>2,3 milyon dosyada ada göre arama için<br><sub>sürücülerinizin kendi dizini</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="En son sürüm" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="İndirmeler" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 ve 11, x64 ve ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Rust ile yazıldı" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT lisansı" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Windows için indir (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="ARM üzerinde Windows için indir (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Kaynaktan derle" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Windows 10 ve 11 için bir yükleyici, yönetici izni gerekmez. Kurulum istemiyor musunuz? <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">Taşınabilir zip</a> dosyasını indirin.</sub>
</p>

> [!NOTE]
> **Arayüz şimdilik İspanyolca.** Uygulamanın kendi çevirileri planlanıyor; bu sayfa 23 dilde mevcut.
> Uygulama henüz kod imzalı olmadığı için Windows SmartScreen ilk seferde "Windows bilgisayarınızı korudu" diyebilir:
> **Ek bilgi**'ye, ardından **Yine de çalıştır**'a tıklayın.

## 0.1.0'daki yenilikler

İlk herkese açık sürüm:

- NTFS değişiklik günlüğüyle güncel tutulan kendi ad diziniyle tüm sürücülerde **anında arama**, ayrıca filtreler (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, `re:` düzenli ifadeleri) ve kayıtlı aramalar.
- **Dört görünüm**: küçük resimli simgeler, liste, sütunlar ve galeri; bunlara ek olarak sekmeler, kenar çubuğu, renkli etiketler ve açık ya da koyu mod.
- Yan panelde **önizleme** ve <kbd>Space</kbd> ile Hızlı Bakış: resimler, sesli video ve ses, PDF, Word, Excel ve PowerPoint, **sözdizimi renkli kod**, yüklemeden **yazı tipleri** ve fareyi oynattıkça dönen **3B modeller** (STL ve OBJ).
- **Klasör gibi arşivler**: ZIP, 7z, RAR, tar ve ISO. ZIP, 7z ve tar içeriden düzenlenebilir; AES-256 parolalı ZIP veya 7z oluşturulabilir.
- İki klasörü karşılaştırmak ve **tek adımda eşitlemek** için **çift panel** (tek yönlü, diğer yönde, iki yönlü veya ayna).
- Duraklatma, hız ve çakışma yönetimiyle **kopyalama kuyruğu** ve neredeyse her şey için **geri alma** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>).
- **Yinelenen dosya bulucu**, **disk kullanım haritası** ve QR kodla yerel ağ üzerinden **telefonunuza dosya gönderme ve telefonunuzdan dosya alma**.
- **Her klavye kısayolu değiştirilebilir** ve ekran okuyucular (Ekran Okuyucusu, NVDA) arayüzü okuyabilir.

Tam liste [CHANGELOG.md](../../CHANGELOG.md) dosyasında.

## Ekran görüntüleri

| | |
|---|---|
| ![Önizlemeli liste](../../docs/capturas/principal.png) Önizleme panelli **liste** | ![Küçük resimli simgeler](../../docs/capturas/iconos.png) Küçük resimli **simgeler** |
| ![Galeri](../../docs/capturas/galeria.png) **Galeri**: büyük bir önizleme ve küçük resim şeridi | ![Sütunlar](../../docs/capturas/columnas.png) Finder'daki gibi **sütunlar** |
| ![Kodlu koyu mod](../../docs/capturas/oscuro-codigo.png) **Koyu mod** ve renkli kod | ![Hızlı Bakış](../../docs/capturas/vista-rapida-codigo.png) <kbd>Space</kbd> ile **Hızlı Bakış** |
| ![3B model](../../docs/capturas/modelo-3d.png) Fareyle dönen **3B modeller** | ![Video](../../docs/capturas/video.png) Fareyi oynatarak ileri geri sardığınız **video** |
| ![Karşılaştırma](../../docs/capturas/comparar.png) İki klasörü karşılaştıran **çift panel** | ![Eşitleme](../../docs/capturas/sincronizar.png) Tek adımda **eşitleme** |
| ![Yinelenenler](../../docs/capturas/duplicados.png) Ada, boyuta ve içeriğe göre **yinelenenler** | ![Disk haritası](../../docs/capturas/mapa.png) **Disk kullanım haritası** |
| ![Komut paleti](../../docs/capturas/paleta.png) **Komut paleti** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Kısayollar](../../docs/capturas/atajos.png) **Yapılandırılabilir kısayollar** |

## Ne kadar hızlı

Tek bir bilgisayarda (Ryzen, NVMe SSD, NVIDIA GT 1030, Windows 11), Windows'un kendi motoruna karşı ölçüldü.

| Görev | Lince Explorer | Windows'un kendi motoru |
|---|--:|--:|
| 100.000 dosyalık klasörü açma, uygulama arka planda | **112 ms** | |
| 100.000 dosyalık klasörü açma, soğuk başlatma | **179 ms** | |
| 100 klasördeki 4 KB'lık 10.000 dosyayı kopyalama | **2,4 sn** | 30 sn |
| 100 klasördeki 20.000 dosyayı Geri Dönüşüm Kutusu'na gönderme | **9–13 ms** | 3,2 sn |
| 2,3 milyon girdili bir sürücüde ada göre arama | **24 ms** | |
| 100.000 dosyalık klasör açıkken bellek | **33 MB** | |
| Arka planda gizliyken bellek | **5–18 MB** | |

<details>
<summary><b>Tüm ölçümler ve nasıl yapıldıkları</b></summary>

#### Klasör açma

Uygulamanın başlatılmasından klasör listesinin durulmasına kadar geçen süre: pencere her 25 ms'de bir
`PrintWindow` ile yakalanır ve "hazır", 500 ms değişiklik olmadan önceki son değişikliktir. Isınma turundan sonra üç çalıştırmanın medyanı.
Pencere / hazır / bellek (Görev Yöneticisi'ndeki değer). Soğuk başlatmada sürücü dizini yüklenmez.

| Soğuk başlatma | Lince Explorer |
|---|---|
| Boş klasör | 124 ms / **151 ms** / **21 MB** |
| 1.000 dosya | 120 ms / **154 ms** / **26 MB** |
| 10.000 dosya | 123 ms / **162 ms** / **26 MB** |
| 100.000 dosya | 123 ms / **179 ms** / **33 MB** |

| Uygulama zaten arka planda çalışıyor | Lince Explorer |
|---|---|
| Boş klasör | 90 ms / **103 ms** / **5 MB** |
| 1.000 dosya | 94 ms / **107 ms** / **7 MB** |
| 10.000 dosya | 90 ms / **105 ms** / **8 MB** |
| 100.000 dosya | 98 ms / **112 ms** / **18 MB** |

#### Kopyalama ve silme

- 100 klasörde 4 KB'lık 10.000 dosya, dönüşümlü 8 tur, medyan: Lince Explorer 2,42 sn, Windows'un kopyalama motoru
  (Dosya Gezgini'nin kullandığı) 29–31 sn. Küçük dosyalar SSD'lerde 16'şar, dönen disklerde birer birer, ağ sürücülerinde 4'er kopyalanır.
- 100 klasördeki 20.000 dosya Geri Dönüşüm Kutusu'na: 9–13 ms, Windows'un motoru 3,2 sn. Dosyalar sürücünün
  `$Recycle.Bin` klasörüne Windows'un kullandığı biçimde taşınır; böylece masaüstündeki Geri Dönüşüm Kutusu onları görür ve geri yükler.

#### Arama

- Dizinle tüm D: sürücüsünde (2,29 milyon girdi) ada göre: 24 ms. C: içindeki tek bir klasörde: 8 ms.
- Tüm bilgisayarda `fecha:hoy` (bugün), üç sürücünün NTFS değişiklik günlüğünden: 2 sn'de 4.494 sonuç.
- Dizini doğrudan NTFS Ana Dosya Tablosu'ndan (MFT) oluşturma: bir USB sabit diskte 1,57 milyon girdi, 137 sn.

#### Neden bu kadar hızlı

- Kendi Direct3D 11 penceresi: ilk kare WARP (Windows'un CPU üzerinde çalışan çizicisi, ~10 ms) ile çizilir, bu sırada ekran kartı
  başka bir iş parçacığında başlar ve bir saniye sonra ekranda hiçbir şey değişmeden işi devralır.
- Simgeler ve dosya türleri diskte önbelleğe alınır, bu yüzden ilk kare zaten eksiksizdir.
- Klasörler `GetFileInformationByHandleEx` ile listelenir (100.000 dosya ~28 ms'de) ve pencerenin iş parçacığında hiçbir disk işi çalışmaz.
- Arka planda, açtığınız klasör pencere henüz gizliyken listelenir ve önceden çizilmiş olarak gösterilir.

</details>

## Neler yapar

- **Gezinme.** Sabitleyebileceğiniz, yeniden adlandırabileceğiniz ve sıralayabileceğiniz sekmeler, farenin yan tuşlarıyla geri ve ileri, çift panel, simgeler, liste, sütunlar
  ve galeri, önizleme paneli, renkli etiketler, "Bu bilgisayar", Geri Dönüşüm Kutusu ve ağ paylaşımları.
- **Arama.** NTFS günlüğüyle güncel tutulan, sürücülerinizin ad dizini (Everything gibi); tür, boyut,
  tarih, yol, içerik ve düzenli ifade filtreleri ile kenar çubuğunda kayıtlı aramalar.
- **Dosyalar.** Geri alma ve yineleme, önizlemeli toplu yeniden adlandırma, istek üzerine klasör boyutları, Windows'un tam bağlam menüsü, diğer tüm uygulamalarla
  sürükle ve bırak, duraklatma ve çakışma yönetimli kopyalama kuyruğu.
- **Arşivler.** ZIP, 7z, RAR, tar ve ISO klasör gibi açılır; ZIP, 7z ve tar içeriden düzenlenebilir.
- **Araçlar.** İki klasörü karşılaştırma ve eşitleme, yinelenenleri bulma, disk kullanım haritası ve Wi-Fi üzerinden telefonunuza dosya gönderip alma.
- **Windows.** İsteğe bağlı olarak bağlam menüsünde "Lince'te aç", <kbd>Win</kbd>+<kbd>E</kbd> ve tüm klasörleri Lince
  Explorer ile açma. Yalnızca `HKEY_CURRENT_USER`'a dokunur ve Ayarlar'dan geri alınır.
- **Arka plan.** Pencereyi kapatmak onu çok az bellekle gizli tutar, böylece neredeyse anında yeniden açılır.

<details>
<summary><b>Klavye</b></summary>

Her kısayol Ayarlar › Kısayollar bölümünden değiştirilebilir.

| Tuşlar | Ne yapar |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> veya <kbd>F1</kbd> | Komut paleti (herhangi bir uygulamadan <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Arama / gelişmiş arama |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Bir klasöre git |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Yeni sekme / sekmeyi kapat |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Simgeler, liste, sütunlar, galeri |
| <kbd>Space</kbd> | Hızlı Bakış |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Çift panel / taraf değiştir |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Karşılaştır / iki tarafı eşitle |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Diğer tarafa kopyala / taşı |
| <kbd>F2</kbd> | Yeniden adlandır (birkaç öğe seçiliyse: toplu yeniden adlandırma) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | Geri Dönüşüm Kutusu / kalıcı olarak sil |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Geri al / yinele |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Klasör boyutları / disk kullanım haritası |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Gizli öğeleri göster |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Ayarlar |

</details>

## Kurulum

**Yükleyici:** [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) dosyasını (ya da ARM üzerinde Windows için
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) dosyasını) indirip çalıştırın. Yalnızca sizin kullanıcı hesabınıza kurulduğu için
yönetici izni istemez (isterseniz bunun yerine "tüm kullanıcılar" seçeneğini seçebilirsiniz), Lince Explorer'ı Başlat menüsüne ekler ve
Windows entegrasyonunu seçmenize olanak tanır: sağ tık menüsünde "Open in Lince", Win+E ve klasörleri varsayılan olarak açma.
Diğer uygulamalar gibi **Ayarlar → Uygulamalar** üzerinden kaldırabilirsiniz.

**Taşınabilir:** [taşınabilir zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip) dosyasını
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)) indirin, istediğiniz yere çıkarın ve `lince.exe` dosyasını çalıştırın.

Windows 10 veya 11 gerekir. Ayarlar `%APPDATA%\Lince` içinde, arama dizini ve önbellekler `%LOCALAPPDATA%\Lince` içinde durur.

Lince Explorer yalnızca Windows'ta çalışır: Direct3D 11, Windows kabuğu, NTFS günlüğü ve Ana Dosya Tablosu, Media Foundation
ve Geri Dönüşüm Kutusu üzerine kuruludur.

<a id="build-from-source"></a>

### Kaynaktan derleme

[Rust](https://rustup.rs) 1.100 veya daha yenisi ve Visual Studio C++ derleme araçları (Rust'ın MSVC araç zinciri bağlama için bunları kullanır) gerekir.

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Yükleyiciyi derlemek için [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 veya daha yenisini kurun ve şunu çalıştırın:
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (çıktı `dist\` klasörüne gider).

`v0.2.0` gibi bir etiket gönderdiğinizde [GitHub Actions](../../.github/workflows/release.yml) testleri çalıştırır, x64 ve ARM64 için derler ve
yükleyicilerle taşınabilir zip dosyalarını sürüme ekler.

<details>
<summary><b>Proje yapısı</b></summary>

| Klasör | İçinde ne var |
|---|---|
| `src/gfx` | Pencere: winit, egui-winit ve bir Direct3D 11 çizicisi |
| `src/app` | Gördüğünüz her şey: sekmeler, görünümler, önizleme, palet, ayarlar, çift panel, eşitleme, yinelenenler |
| `src/search` | Sürücü dizini, NTFS günlüğü ve diski dolaşarak arama |
| `src/archive` | ZIP, 7z, RAR, tar ve ISO: listeleme, okuma, çıkarma, düzenleme |
| `src/win` | Windows ile konuşan her şey: listeleme, simgeler, kabuk menüsü, Geri Dönüşüm Kutusu, video, PDF, yazı tipleri, 3B |
| `src/core` | Testli saf mantık: doğal sıralama, sorgular, biçimler, satır farkları |
| `vendor/egui-winit` | AltGr'nin metin yazabilmesi için tek satırlık düzeltme içeren egui-winit |

Daha fazla ayrıntı (İspanyolca): [özellikler](../../docs/FUNCIONES.md), [mimari](../../docs/ARQUITECTURA.md), [performans](../../docs/RENDIMIENTO.md).

</details>

## Katkıda bulunma

Hata bildirimleri, fikirler ve pull request'ler memnuniyetle karşılanır: [CONTRIBUTING.md](../../CONTRIBUTING.md) dosyasına bakın. Güvenlik sorunlarını lütfen
[SECURITY.md](../../SECURITY.md) dosyasında anlatıldığı gibi gizli olarak bildirin.

## Teşekkürler

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  ve `Cargo.toml` içindeki diğer crate'ler.
- RAR arşivleri, Rust ile yazılmış bir RAR okuyucu olan [rarchive](https://crates.io/crates/rarchive) (MIT) ile okunur.
- Dosya türü simgeleri [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT) kaynaklıdır.

## Lisans

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Lince Explorer adı, logosu ve simgesi `docs/marca/` ve `assets/` içindedir.
