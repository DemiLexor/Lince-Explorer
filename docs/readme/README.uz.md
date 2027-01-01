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

## 0.1.13 versiyasida nima yangi

- **Lince Mini**: istalgan ilovada <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> ni bosing, faylni toping va uni toʻgʻridan-toʻgʻri Premiere, Blender yoki kod muharriringizga sudrab tashlang.
- **Tanlanganga mos amallar**: rasmlar (formatga oʻtkazish, oʻlchamini oʻzgartirish, siqish, metamaʼlumotlar, solishtirish), arxivlar (ichini koʻrish, shu yerga chiqarish, tekshirish) va kod loyihalari (terminal, muharrir, Git holati va oʻzgarishlar).
- **Papka qiyofasi**: papkaga oʻz rangi, nishoni, belgisi va fonini bering.

Toʻliq roʻyxat [CHANGELOG.md](../../CHANGELOG.md) faylida.

## Imkoniyatlar

### Windows 11 kabi koʻrinish va his

Varaqlar eng tepada joylashgan, asboblar paneli butun oyna boʻylab choʻzilgan, yon panelda esa sevimlilaringiz, disklar (qanchalik toʻlganini koʻrsatuvchi chiziq bilan), tarmoq va rangli teglar turadi. Yorugʻ rejim, qorongʻi rejim yoki Windows qaysi birini ishlatsa, oʻsha.

**Manzil satri.** Papka nomini bosing (yoki <kbd>Ctrl</kbd>+<kbd>L</kbd> ni bosing) va yoʻlni yozing. Soʻnggi papkalaringiz ochiluvchi roʻyxatda chiqadi, yozayotganingizda esa mos keladigan ichki papkalar taklif qilinadi: tanlash uchun <kbd>↑</kbd>/<kbd>↓</kbd>, toʻldirish uchun <kbd>Tab</kbd>, oʻtish uchun <kbd>Enter</kbd>. U `%VARIABLES%`, tarmoq yoʻllari va `cmd` yoki `code .` kabi buyruqlarni ham qabul qiladi.

![Soʻnggi papkalar va takliflar bilan manzil satri](../capturas/barra-direcciones.png)

**Buyruqlar paneli.** Yangi papka yoki matnli hujjat, kesish, nusxalash, qoʻyish, qayta nomlash, ulashish va oʻchirish, shuningdek **Saralash** va **Koʻrinish** menyulari. Tanlaganingiz Windows’dagidek oʻz amallarini qoʻshadi: rasmlar uchun *Ish stoli foni qilib oʻrnatish* va *Chapga/oʻngga burish*, arxivlar uchun *Hammasini chiqarish*.

![Saralash menyusi bilan buyruqlar paneli](../capturas/barra-comandos.png)

### Papkani koʻrishning toʻrt usuli

Saralanadigan va oʻlchami oʻzgaradigan ustunlar hamda oʻng tomonda tafsilotlar paneli bilan **roʻyxat**.

![Tafsilotlar paneli bilan roʻyxat koʻrinishi](../capturas/principal.png)

Haqiqiy eskizli **belgilar**: fotosuratlar, videolar, PDF, Office hujjatlari va 3D modellar. Har bir fayl odatiy belgisi yoki eskizini saqlaydi, burchakdagi kichik nishon esa bir qarashda uning turini aytib beradi (1 100 dan ortiq kengaytma, Material Icon Theme uslubida).

![Eskizlar va fayl turi nishonlari bilan belgilar](../capturas/iconos.png)

**Windows’dagidek belgi oʻlchamlari**: juda katta, katta, oʻrtacha va kichik — Koʻrinish menyusidan, yoki ular orasidagi istalgan oʻlcham — <kbd>Ctrl</kbd> + sichqoncha gʻildiragi yoki holat satridagi surgich bilan.

![Juda katta belgilar va Koʻrinish menyusi](../capturas/tamanos-iconos.png)

**Ustunlar**, macOS Finder’dagidek: har bir papka keyingi ustunda ochiladi, oxirgi ustun esa faylni oldindan koʻrsatadi.

![JSON oldindan koʻrish bilan ustunlar koʻrinishi](../capturas/columnas.png)

**Galereya**: tepada katta oldindan koʻrish, pastda eskizlar tasmasi — fotosuratlarni <kbd>←</kbd> va <kbd>→</kbd> bilan varaqlash uchun.

![Galereya koʻrinishi](../capturas/galeria.png)

### Boshqa ilovani ochmasdan deyarli hamma narsani oldindan koʻrish

Tafsilotlar paneli faylni koʻrsatadi, <kbd>Space</kbd> esa uni katta qilib ochadi (Tezkor koʻrish, Quick Look). Boshqa hech qanday dastur oʻrnatish shart emas.

**3D modellar** (glTF/GLB, FBX, 3MF, STL va OBJ) ustidan sichqonchani yurgizganingizda aylanadi. Bambu Studio, PrusaSlicer yoki Cura’dan olingan 3MF fayllar ichidagi rasmni koʻrsatadi.

![Tafsilotlar panelidagi 3D model](../capturas/modelo-3d.png)

Barcha sahifalari bilan **PDF**, shuningdek Word, Excel va PowerPoint.

![Tafsilotlar panelidagi PDF](../capturas/pdf.png)

**Video va audio** ovoz bilan ijro etiladi; belgilar koʻrinishida sichqonchani video ustidan yurgizsangiz, YouTube’dagidek uni oldinga-orqaga aylantiradi.

![Tafsilotlar panelidagi video](../capturas/video.png)

**Sintaksisi rangli kod** (30 ga yaqin til) va matn — panelda yoki <kbd>Space</kbd> bilan.

![JavaScript faylini tezkor koʻrish](../capturas/vista-rapida-codigo.png)

Oʻrnatmasdan **shriftlar**, nomi va muallifi bilan.

![Shriftni oldindan koʻrish](../capturas/fuente.png)

### Arxivlar papka kabi ochiladi

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) va ISO ikki marta bosish bilan ochiladi va ularni istalgan papka kabi koʻrib chiqasiz, ichida eskizlar va oldindan koʻrish bilan. ZIP, 7z va tar ichidan oʻzgartiriladi: qoʻyish, qayta nomlash, oʻchirish yoki papka qoʻshish. Parolli arxivlar uni faqat bir marta soʻraydi.

![ZIP ichi, eskizlar bilan](../capturas/zip.png)

RAR Rust’da yozilgan oʻquvchi bilan oʻqiladi; WinRAR kerak emas.

![RAR ichi, kodni oldindan koʻrish bilan](../capturas/rar.png)

Ixtiyoriy AES-256 paroli bilan ZIP yoki 7z ga **siqish**.

![Uchta fotosuratni siqish](../capturas/comprimir.png)

### Qidiruv

Butun disklar boʻylab **bir zumda qidiruv**: Lince fayl nomlarining oʻz indeksini yuritadi (Everything kabi) va uni NTFS oʻzgarishlar jurnalidan yangilab boradi. Shu papkada, uning ichki papkalarida yoki hamma joyda qidiring.

![Qidiruv natijalari](../capturas/buscar.png)

Qidiruv maydonidagi filtr tugmasi (yoki <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>) bilan **kengaytirilgan qidiruv**: turi, hajmi, sanasi, yoʻli, fayllar ichidagi matn va muntazam ifodalar — bosiladigan chiplar yoki yoziladigan soʻzlar koʻrinishida (`tipo:imagen tamaño:>60kb`). Qidiruvni saqlang — u yon panelda qoladi.

![Filtrlar bilan kengaytirilgan qidiruv](../capturas/busqueda-avanzada.png)

### Vositalar

Hammasi **Vositalar** menyusida (kalit belgisi) bir bosish masofasida, har birida nima qilishini aytadigan bir qator izoh bor.

![Vositalar menyusi](../capturas/herramientas.png)

**Ikki panel va solishtirish.** Ikki papka yonma-yon (<kbd>Ctrl</kbd>+<kbd>D</kbd>), ular oʻrtasida nusxalash yoki koʻchirish uchun. *Solishtirish* faqat bir tomonda bor yoki farq qiladigan narsalarni belgilaydi.

![Ikki papkani solishtirish](../capturas/comparar.png)

Bir qadamda **sinxronlash**: chapdan oʻngga, oʻngdan chapga, ikki tomonga yoki koʻzgu rejimida. Bajarishdan oldin nima nusxalanishini koʻrsatadi.

![Ikki papkani sinxronlash](../capturas/sincronizar.png)

**Dublikatlarni topish**: nomi, hajmi va tarkibi bir xil fayllar, qaytarib olinadigan joy boʻyicha guruhlangan. Eng eski yoki eng yangi nusxani qoldiring, qolganini Savatga yuboring.

![Dublikatlar](../capturas/duplicados.png)

**Disk bandligi xaritasi**: egallagan joyiga teng toʻrtburchaklar, turi boʻyicha ranglangan, izoh bilan. Ichiga kirish uchun papkani bosing.

![Disk bandligi xaritasi](../capturas/mapa.png)

Roʻyxatda soʻrov boʻyicha **papka hajmlari** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![Roʻyxatdagi papka hajmlari](../capturas/tamanos-carpetas.png)

**Wi-Fi orqali telefon.** QR kodni telefoningiz bilan skanerlang va fotosurat hamda videolarni kompyuterga yuboring, yoki kompyuterda fayllarni tanlab, ularni telefonga yuklab oling. Hech narsa internet orqali oʻtmaydi va telefonda hech qanday ilova kerak emas.

![Telefondan fayllarni qabul qilish](../capturas/telefono.png)

Istalgan fayl yoki papka uchun **rangli teglar**, teg qoʻyilgan barcha fayllarni koʻrish uchun yon panelda roʻyxatlangan.

![Rangli teglar](../capturas/etiquetas.png)

**Ommaviy qayta nomlash** (bir nechta fayl tanlanganda <kbd>F2</kbd>): topish va almashtirish, oldiga yoki ortiga qoʻshish, raqamlash — har bir yangi nomni oldindan koʻrish bilan.

![Ommaviy qayta nomlash](../capturas/renombrar.png)

### Tartiblash va himoya

**Tartiblash** (buyruqlar panelida, Saralash va Koʻrinish yonida): har bir fayl turi uchun bitta papka yaratadi va tarqoq fayllarni unga koʻchiradi — kengaytma boʻyicha (`pdf`, `html`, `jpg`…) yoki tur boʻyicha (Rasmlar, Hujjatlar, Videolar, Kod, 3D modellar…). Hech narsa koʻchirilishidan oldin har bir papkani koʻrasiz, hali yuklanayotgan yoki ochiq fayllar joyida qoladi, <kbd>Ctrl</kbd>+<kbd>Z</kbd> esa hammasini joyiga qaytaradi.

![Papkani fayl turi boʻyicha tartiblash](../capturas/organizar.png)

**Javon** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd> yoki fayllarni ustiga torting): turli papkalardagi fayllar uchun patnis. Soʻng hammasini turgan papkangizga nusxalang yoki koʻchiring yoxud ularni birga istalgan ilovaga torting.

![Bir nechta papkadan fayllar solingan javon](../capturas/estante.png)

**Avtomatik qoidalar**: "Yuklanmalar papkasiga nima tushsa, PDF boʻlsa, Hujjatlar\PDF\\{año} ga ketadi". Har bir fayl yuklab olinishi tugagach koʻchiriladi — Lince ochiq boʻlganda ham, fonda ishlaganda ham; qoida koʻchirish oʻrniga nusxalashi, nomning bir qismiga mos kelishi va papkada allaqachon bor narsalarga ham qoʻllanishi mumkin. Har bir koʻchirishni bekor qilish mumkin.

![Avtomatik qoidalar](../capturas/reglas.png)

**Shifrlangan seyf** (Yangi › Shifrlangan seyf): parol bilan himoyalangan, boshqa papkalar kabi ochiladigan papka; ichida oldindan koʻrish, sudrab tashlash va qayta nomlash ishlaydi. Yopiq holatda uning tarkibi va hatto fayl nomlari ham shifrlangan boʻladi (AES-256). Lince fonga oʻtganda seyf oʻzi yopiladi, undan ochilgan fayllar esa vaqtinchalik papkadan oʻchirib tashlanadi. Bu standart 7z fayli, shuning uchun uni 7-Zip ham parol bilan ocha oladi.

![Ochiq seyf ichida](../capturas/boveda.png)

Faylning **oldingi versiyalari** (oʻng tugma › Oldingi versiyalar): Windows Fayllar tarixi va tom suratlaridan allaqachon saqlab qoʻyadigan nusxalar. Birini oching, fayl yoniga saqlang yoki tiklang (joriysi Savatga ketadi). Agar Windows nusxa saqlamayotgan boʻlsa, Fayllar tarixini qanday yoqishni tushuntiradi.

![Faylning oldingi versiyalari](../capturas/versiones.png)

### Lince Mini

Video montaj qilayotganingizda, Blender’da modellashtirayotganingizda yoki kod yozayotganingizda <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> ni bosing: sichqoncha yonida, hamma narsaning ustida kichik Lince oynasi paydo boʻladi. Faylni topish uchun yozing (yoki javon, soʻnggi papkalaringiz va joylar orqali koʻrib chiqing) va uni ishlatayotgan ilovangizga toʻgʻridan-toʻgʻri sudrab tashlang. Oyna almashtirish ham, toʻliq fayl menejeri ham, diqqatni yoʻqotish ham yoʻq. <kbd>Ctrl</kbd>+bosish birga sudrash uchun bir nechta faylni tanlaydi, <kbd>Enter</kbd> ochadi, <kbd>Ctrl</kbd>+<kbd>Enter</kbd> faylni toʻliq Lince’da koʻrsatadi, <kbd>Esc</kbd> yoki boshqa istalgan joyni bosish esa hammasini avvalgi holiga qaytaradi.

![Lince Mini](../capturas/mini.png)

### Tanlanganga mos amallar

Oʻng tugma (yoki buyruqlar panelida paydo boʻladigan tugma) tanlangan narsa uchun mantiqli boʻlgan amallarni tepaga chiqaradi, ichki menyularsiz va keraksiz variantlarsiz:

- **Rasmlar**: PNG, JPG, WebP, BMP, TIFF yoki GIF formatiga oʻtkazish; foiz boʻyicha yoki maksimal oʻlchamgacha oʻlchamini oʻzgartirish; JPG sifatida siqish; sarlavha, mualliflar, teglar, izohlar va reytingni tahrirlash; kamera, GPS va boshqa metamaʼlumotlarni qayta siqmasdan olib tashlash; ikkita rasmni yonma-yon solishtirish. Har doim asl fayl yonida yangi fayl yaratiladi va <kbd>Ctrl</kbd>+<kbd>Z</kbd> uni olib tashlaydi.
- **Arxivlar**: ichini koʻrish, shu yerga chiqarish (ortiqcha papkasiz), papkaga chiqarish va hech narsa shikastlanmaganini tekshirish.
- **Kod loyihalari** (Rust, Node.js, Python, .NET, Go, Unity… yoki istalgan Git repozitoriysi): terminal ochish, papkani VS Code, Cursor, VSCodium yoki Zed’da ochish, Git holatini (tarmoq, oʻzgargan fayllar, oxirgi commit) va oʻzgarishlarni rangli koʻrish.

![Buyruqlar panelidagi rasm amallari](../capturas/acciones-imagen.png)

![Uchta rasmning oʻlchamini birdaniga oʻzgartirish](../capturas/redimensionar.png)

![Arxiv amallari](../capturas/acciones-zip.png)

![Loyihaning Git oʻzgarishlari](../capturas/git.png)

### Papkalaringiz — oʻzingiz xohlagandek

**Papkani sozlash** (papkaga oʻng tugma): rang, nishon (rasmlar, musiqa, kod, Git, Blender, qulf…), belgi sifatida oʻz rasmingiz hamda papka ochilganda fon sifatida rang yoki rasm. Lince buni oʻzi saqlaydi, shuning uchun istalgan diskda ishlaydi, papkaga ham, uning `desktop.ini` fayliga ham tegmaydi va papka nomini oʻzgartirganingizda ham unga ergashadi.

![Oʻz ranglari va nishonlari bor papkalar](../capturas/identidad.png)

![Papkani sozlash](../capturas/personalizar.png)

![Oʻz foni bor papka](../capturas/fondo.png)

### Barcha buyruqlar va yorliqlar

**Buyruqlar palitrasi** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): nima qilmoqchi ekaningizni yozing.

![Buyruqlar palitrasi](../capturas/paleta.png)

**Sozlamalar**: tashqi koʻrinish, oyna tugmalari oʻngda yoki chapda, fayl belgilari, standart koʻrinish, qidiruv, telefon va Windows bilan integratsiya.

![Sozlamalar](../capturas/ajustes.png)

**Har bir klaviatura yorligʻini oʻzgartirish mumkin**, bitta buyruqning esa bir nechta yorligʻi boʻlishi mumkin.

![Klaviatura yorliqlari](../capturas/atajos.png)

### Qorongʻi rejim

![Qorongʻi rejim](../capturas/oscuro.png)

### Yana

- Nusxalash, koʻchirish, qayta nomlash, oʻchirish, yangi papkalar va arxivlar uchun **bekor qilish va qaytarish** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>).
- Pauza, tezlik va ziddiyatlarni hal qilish imkoniyatli **nusxalash navbati**.
- Mahkamlash, qayta nomlash va tartibini oʻzgartirish mumkin boʻlgan **varaqlar**, sichqonchaning yon tugmalari bilan orqaga va oldinga.
- **Tarmoq**: tarmogʻingizdagi kompyuterlar va umumiy papkalar, yoki `\\server` ga ulanish (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Windows’ning toʻliq kontekst menyusi** (7-Zip, Git, antivirus, “Yuborish”…) va boshqa barcha ilovalar bilan sudrab tashlash.
- **Windows bilan integratsiya** (ixtiyoriy): kontekst menyusida “Lince’da ochish”, <kbd>Win</kbd>+<kbd>E</kbd> va barcha papkalarni Lince Explorer’da ochish. Faqat `HKEY_CURRENT_USER`ga tegadi va Sozlamalardan bekor qilinadi.
- **Doim tayyor**: oynani yopganda u juda kam xotira bilan yashirin holda qoladi, shuning uchun deyarli bir zumda qayta ochiladi.
- **Ekran oʻqish dasturlari** (Hikoyachi, NVDA) interfeysni oʻqiy oladi.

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

## Klaviatura

<details>
<summary><b>Barcha yorliqlarni koʻrsatish</b></summary>

Har bir yorliqni Sozlamalar › Yorliqlar boʻlimida oʻzgartirish mumkin.

| Tugmalar | Nima qiladi |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> yoki <kbd>F1</kbd> | Buyruqlar palitrasi |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Lince Mini, istalgan ilovadan |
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
