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

## 0.1.13'teki yenilikler

- **Lince Mini**: herhangi bir uygulamada <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> tuşlarına basın, bir dosya bulun ve onu doğrudan Premiere, Blender ya da kod düzenleyicinize sürükleyin.
- **Seçtiğinize uyan eylemler**: resimler (dönüştür, yeniden boyutlandır, sıkıştır, meta veriler, karşılaştır), arşivler (içine bak, buraya çıkar, denetle) ve kod projeleri (terminal, düzenleyici, Git durumu ve değişiklikler).
- **Klasör kimliği**: bir klasöre kendi rengini, rozetini, simgesini ve arka planını verin.

Tam liste [CHANGELOG.md](../../CHANGELOG.md) dosyasında.

## Özellikler

### Windows 11 gibi görünür, Windows 11 gibi hissettirir

Sekmeler en üstte durur, araç çubuğu pencere boyunca uzanır ve kenar çubuğunda sık kullanılanlarınız, sürücüleriniz (ne kadar dolu olduklarını gösteren bir çubukla), ağ ve renkli etiketler bulunur. Açık mod, koyu mod ya da Windows hangisini kullanıyorsa o.

**Adres çubuğu.** Klasör adına tıklayın (veya <kbd>Ctrl</kbd>+<kbd>L</kbd> tuşlarına basın) ve bir yol yazın. Son klasörleriniz açılır ve siz yazdıkça eşleşen alt klasörleri önerir: seçmek için <kbd>↑</kbd>/<kbd>↓</kbd>, tamamlamak için <kbd>Tab</kbd>, gitmek için <kbd>Enter</kbd>. `%VARIABLES%`, ağ yolları ve `cmd` ya da `code .` gibi komutları da kabul eder.

![Son klasörler ve önerilerle adres çubuğu](../capturas/barra-direcciones.png)

**Komut çubuğu.** Yeni klasör veya metin belgesi, kes, kopyala, yapıştır, yeniden adlandır, paylaş ve sil, ayrıca **Sırala** ve **Görünüm** menüleri. Seçtiğiniz şey, Windows'taki gibi kendi eylemlerini ekler: resimler için *Masaüstü arka planı olarak ayarla* ve *Sola/Sağa döndür*, arşivler için *Tümünü ayıkla*.

![Sırala menüsü açık komut çubuğu](../capturas/barra-comandos.png)

### Bir klasörü görmenin dört yolu

Sıralanabilir, yeniden boyutlandırılabilir sütunlar ve sağda ayrıntılar paneliyle **liste**.

![Ayrıntılar panelli liste görünümü](../capturas/principal.png)

Gerçek küçük resimlerle **simgeler**: fotoğraflar, videolar, PDF, Office belgeleri ve 3B modeller. Her dosya alışılmış simgesini veya küçük resmini korur, köşesindeki küçük bir rozet de türünü bir bakışta gösterir (1.100'den fazla uzantı, Material Icon Theme tarzında).

![Küçük resimler ve dosya türü rozetleriyle simgeler](../capturas/iconos.png)

**Windows'taki gibi simge boyutları**: Görünüm menüsünden çok büyük, büyük, orta ve küçük ya da <kbd>Ctrl</kbd> + fare tekerleği veya durum çubuğundaki kaydırıcıyla aradaki herhangi bir boyut.

![Çok büyük simgeler ve Görünüm menüsü](../capturas/tamanos-iconos.png)

macOS Finder'daki gibi **sütunlar**: her klasör bir sonraki sütunda açılır ve sonuncusu dosyanın önizlemesini gösterir.

![JSON önizlemeli sütun görünümü](../capturas/columnas.png)

**Galeri**: üstte büyük bir önizleme, altta bir küçük resim şeridi; fotoğraflar arasında <kbd>←</kbd> ve <kbd>→</kbd> ile gezinin.

![Galeri görünümü](../capturas/galeria.png)

### Başka bir uygulama açmadan neredeyse her şeyin önizlemesi

Ayrıntılar paneli dosyayı gösterir, <kbd>Space</kbd> ise onu büyük açar (Quick Look). Başka bir program yüklemeniz gerekmez.

**3B modeller** (glTF/GLB, FBX, 3MF, STL ve OBJ) fareyi üzerlerinde gezdirdikçe döner. Bambu Studio, PrusaSlicer veya Cura'dan gelen 3MF dosyaları içlerindeki resmi gösterir.

![Ayrıntılar panelinde bir 3B model](../capturas/modelo-3d.png)

Tüm sayfalarıyla **PDF**, ayrıca Word, Excel ve PowerPoint.

![Ayrıntılar panelinde bir PDF](../capturas/pdf.png)

**Video ve ses** sesli oynatılır; simge görünümünde fareyi bir videonun üzerinde gezdirmek, YouTube'daki gibi videoyu ileri geri sarar.

![Ayrıntılar panelinde bir video](../capturas/video.png)

**Sözdizimi renkli kod** (yaklaşık 30 dil) ve metin, panelde veya <kbd>Space</kbd> ile.

![Bir JavaScript dosyasında Hızlı Bakış](../capturas/vista-rapida-codigo.png)

Yüklemeden, adı ve tasarımcısıyla birlikte **yazı tipleri**.

![Bir yazı tipi önizlemesi](../capturas/fuente.png)

### Arşivler klasör gibi açılır

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) ve ISO çift tıklamayla açılır; içlerinde, küçük resimler ve önizlemelerle, herhangi bir klasördeki gibi gezinirsiniz. ZIP, 7z ve tar içeriden değiştirilebilir: yapıştırma, yeniden adlandırma, silme veya klasör ekleme. Parolalı arşivler parolayı bir kez sorar.

![Küçük resimlerle bir ZIP'in içi](../capturas/zip.png)

RAR, Rust ile yazılmış bir okuyucuyla okunur; WinRAR gerekmez.

![Kod önizlemesiyle bir RAR'ın içi](../capturas/rar.png)

İsteğe bağlı AES-256 parolasıyla ZIP veya 7z olarak **sıkıştırma**.

![Üç fotoğrafı sıkıştırma](../capturas/comprimir.png)

### Arama

Tüm sürücülerde **anında arama**: Lince kendi dosya adı dizinini tutar (Everything gibi) ve onu NTFS değişiklik günlüğünden günceller. Bu klasörde, alt klasörlerinde veya her yerde arayın.

![Arama sonuçları](../capturas/buscar.png)

Arama kutusundaki filtre düğmesiyle (veya <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>) **gelişmiş arama**: tür, boyut, tarih, yol, dosyaların içindeki metin ve düzenli ifadeler; tıkladığınız çipler ya da yazdığınız sözcükler olarak (`tipo:imagen tamaño:>60kb`). Bir aramayı kaydedin, kenar çubuğunda kalsın.

![Filtrelerle gelişmiş arama](../capturas/busqueda-avanzada.png)

### Araçlar

Her şey **Araçlar** menüsünde (İngiliz anahtarı) bir tık uzağınızda; her birinde ne yaptığını anlatan bir satır var.

![Araçlar menüsü](../capturas/herramientas.png)

**Çift panel ve karşılaştırma.** Aralarında kopyalamak veya taşımak için yan yana iki klasör (<kbd>Ctrl</kbd>+<kbd>D</kbd>). *Karşılaştır*, yalnızca bir tarafta olanı veya farklı olanı işaretler.

![İki klasörü karşılaştırma](../capturas/comparar.png)

Tek adımda **eşitleme**: soldan sağa, sağdan sola, iki yönlü veya ayna. Yapmadan önce neyin kopyalanacağını gösterir.

![İki klasörü eşitleme](../capturas/sincronizar.png)

**Yinelenen dosya bulucu**: aynı ada, boyuta ve içeriğe sahip dosyalar, geri kazanacağınız alana göre gruplanır. En eski veya en yeni kopyayı tutun, gerisini Geri Dönüşüm Kutusu'na gönderin.

![Yinelenenler](../capturas/duplicados.png)

**Disk kullanım haritası**: kapladıkları alan kadar büyük, türe göre renklendirilmiş dikdörtgenler ve bir gösterge. İçine girmek için bir klasöre tıklayın.

![Disk kullanım haritası](../capturas/mapa.png)

Listede istek üzerine **klasör boyutları** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![Listede klasör boyutları](../capturas/tamanos-carpetas.png)

**Wi-Fi üzerinden telefon.** QR kodunu telefonunuzla tarayıp fotoğraf ve videoları bilgisayara gönderin ya da bilgisayarda dosyaları seçip telefona indirin. Hiçbir şey internetten geçmez ve telefonda uygulama gerekmez.

![Telefondan dosya alma](../capturas/telefono.png)

Herhangi bir dosya veya klasör için **renkli etiketler**; bir etikete sahip tüm dosyaları görmek için kenar çubuğunda listelenir.

![Renkli etiketler](../capturas/etiquetas.png)

**Toplu yeniden adlandırma** (birkaç dosya seçiliyken <kbd>F2</kbd>): bul ve değiştir, başa veya sona ekle, numaralandır; her yeni adın önizlemesiyle.

![Toplu yeniden adlandırma](../capturas/renombrar.png)

### Düzenleme ve koruma

**Düzenle** (komut çubuğunda, Sırala ve Görünüm'ün yanında): her dosya türü için bir klasör oluşturur ve dağınık dosyaları içine taşır; uzantıya göre (`pdf`, `html`, `jpg`…) ya da türe göre (Resimler, Belgeler, Videolar, Kod, 3B modeller…). Herhangi bir şey taşınmadan önce her klasörü görürsünüz; hâlâ inmekte olan ya da açık olan dosyalar yerinde kalır ve <kbd>Ctrl</kbd>+<kbd>Z</kbd> her şeyi geri koyar.

![Bir klasörü dosya türüne göre düzenleme](../capturas/organizar.png)

**Raf** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd> ya da dosyaları üzerine sürükleyin): farklı klasörlerden dosyalar için bir tepsi. Sonra hepsini bulunduğunuz klasöre kopyalayın veya taşıyın ya da hepsini birlikte herhangi bir uygulamaya sürükleyin.

![Birkaç klasörden dosyalar içeren raf](../capturas/estante.png)

**Otomatik kurallar**: "İndirilenler'e ne gelirse, PDF ise Belgeler\PDF\\{año} klasörüne gider". Her dosya, inmesi bittiğinde taşınır; Lince açıkken de arka plandayken de. Bir kural taşımak yerine kopyalayabilir, adın bir kısmıyla eşleşebilir ve zaten orada olanlara da uygulanabilir. Her taşıma geri alınabilir.

![Otomatik kurallar](../capturas/reglas.png)

**Şifreli kasa** (Yeni › Şifreli kasa): diğer klasörler gibi açılan, parolayla korunan bir klasör; içinde önizleme, sürükle-bırak ve yeniden adlandırma çalışır. Kapalıyken içeriği, hatta dosya adları bile şifrelidir (AES-256). Lince arka plana geçtiğinde kendiliğinden kapanır ve içinden açılan dosyalar geçici klasörden silinir. Standart bir 7z dosyasıdır, bu yüzden 7-Zip de onu parolayla açabilir.

![Açık bir kasanın içi](../capturas/boveda.png)

Bir dosyanın **önceki sürümleri** (sağ tık › Önceki sürümler): Windows'un Dosya Geçmişi ve birim anlık görüntülerinden zaten tuttuğu kopyalar. Birini açın, dosyanın yanına kaydedin ya da geri yükleyin (geçerli sürüm Geri Dönüşüm Kutusu'na gider). Windows kopya tutmuyorsa, Dosya Geçmişi'nin nasıl açılacağını anlatır.

![Bir dosyanın önceki sürümleri](../capturas/versiones.png)

### Lince Mini

Video düzenlerken, Blender'da modelleme yaparken ya da kod yazarken <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> tuşlarına basın: farenin yanında, her şeyin üstünde küçük bir Lince penceresi belirir. Bir dosya bulmak için yazın (ya da raf, son klasörleriniz ve konumlar arasında gezinin) ve onu doğrudan kullandığınız uygulamaya sürükleyin. Pencere değiştirmek yok, gezginin tamamını açmak yok, odak kaybı yok. <kbd>Ctrl</kbd>+tık birlikte sürüklemek için birkaç dosya seçer, <kbd>Enter</kbd> açar, <kbd>Ctrl</kbd>+<kbd>Enter</kbd> dosyayı tam Lince'te gösterir, <kbd>Esc</kbd> ya da başka herhangi bir yere tıklamak ise her şeyi eski haline getirir.

![Lince Mini](../capturas/mini.png)

### Seçtiğinize uyan eylemler

Sağ tık (ya da komut çubuğunda beliren düğme), seçime uygun olanı en üste koyar; alt menüler ve işe yaramayan seçenekler olmadan:

- **Resimler**: PNG, JPG, WebP, BMP, TIFF veya GIF'e dönüştürme; yüzdeyle ya da en fazla belirli bir boyuta yeniden boyutlandırma; JPG olarak sıkıştırma; başlık, yazarlar, etiketler, yorumlar ve derecelendirmeyi düzenleme; kamera, GPS ve diğer meta verileri yeniden sıkıştırmadan kaldırma; iki resmi yan yana karşılaştırma. Her zaman orijinalin yanında yeni bir dosya oluşturulur ve <kbd>Ctrl</kbd>+<kbd>Z</kbd> onu kaldırır.
- **Arşivler**: içine bakma, buraya çıkarma (fazladan klasör olmadan), bir klasöre çıkarma ve hiçbir şeyin bozuk olmadığını denetleme.
- **Kod projeleri** (Rust, Node.js, Python, .NET, Go, Unity… ya da herhangi bir Git deposu): terminal açma, klasörü VS Code, Cursor, VSCodium veya Zed'de açma, Git durumunu (dal, değişen dosyalar, son commit) ve değişiklikleri renkli olarak görme.

![Komut çubuğunda resim eylemleri](../capturas/acciones-imagen.png)

![Üç fotoğrafı aynı anda yeniden boyutlandırma](../capturas/redimensionar.png)

![Arşiv eylemleri](../capturas/acciones-zip.png)

![Bir projenin Git değişiklikleri](../capturas/git.png)

### Klasörleriniz, sizin tarzınız

**Klasörü özelleştir** (bir klasöre sağ tık): bir renk, bir rozet (resimler, müzik, kod, Git, Blender, kilit…), simge olarak kendi resminiz ve açtığınızda arka plan olarak bir renk ya da resim. Lince bunları kendisi saklar; bu yüzden her sürücüde çalışır, klasöre ya da onun `desktop.ini` dosyasına dokunmaz ve klasörü yeniden adlandırdığınızda onu izler.

![Kendi renkleri ve rozetleri olan klasörler](../capturas/identidad.png)

![Klasörü özelleştir](../capturas/personalizar.png)

![Kendi arka planı olan bir klasör](../capturas/fondo.png)

### Her komut ve kısayol

**Komut paleti** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): ne yapmak istediğinizi yazın.

![Komut paleti](../capturas/paleta.png)

**Ayarlar**: görünüm, sağda veya solda pencere düğmeleri, dosya simgeleri, varsayılan görünüm, arama, telefon ve Windows tümleştirmesi.

![Ayarlar](../capturas/ajustes.png)

**Her klavye kısayolu değiştirilebilir** ve bir komutun birden fazla kısayolu olabilir.

![Klavye kısayolları](../capturas/atajos.png)

### Koyu mod

![Koyu mod](../capturas/oscuro.png)

### Ve ayrıca

- Kopyalama, taşıma, yeniden adlandırma, silme, yeni klasörler ve arşivler için **geri alma ve yineleme** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>).
- Duraklatma, hız ve çakışma yönetimiyle **kopyalama kuyruğu**.
- Sabitleyebileceğiniz, yeniden adlandırabileceğiniz ve sıralayabileceğiniz **sekmeler**; farenin yan tuşlarıyla geri ve ileri.
- **Ağ**: ağınızdaki bilgisayarlar ve paylaşılan klasörler ya da `\\server` adresine bağlanma (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Windows'un tam bağlam menüsü** (7-Zip, Git, virüsten koruma, "Gönder"…) ve diğer tüm uygulamalarla sürükle ve bırak.
- **Windows tümleştirmesi** (isteğe bağlı): bağlam menüsünde "Lince'te aç", <kbd>Win</kbd>+<kbd>E</kbd> ve tüm klasörleri Lince Explorer ile açma. Yalnızca `HKEY_CURRENT_USER`'a dokunur ve Ayarlar'dan geri alınır.
- **Her zaman hazır**: pencereyi kapatmak onu çok az bellekle gizli tutar, böylece neredeyse anında yeniden açılır.
- **Ekran okuyucular** (Ekran Okuyucusu, NVDA) arayüzü okuyabilir.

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

## Klavye

<details>
<summary><b>Tüm kısayolları göster</b></summary>

Her kısayol Ayarlar › Kısayollar bölümünden değiştirilebilir.

| Tuşlar | Ne yapar |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> veya <kbd>F1</kbd> | Komut paleti |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Lince Mini, herhangi bir uygulamadan |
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
