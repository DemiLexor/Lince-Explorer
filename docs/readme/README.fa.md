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
  <b>فارسی</b> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: یک فایل‌اکسپلورر متن‌باز برای Windows، نوشته‌شده با Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>فایل‌اکسپلورری برای Windows که هیچ‌وقت منتظر دیسک نمی‌ماند.</b><br>
  جست‌وجوی فوری، زبانه‌ها، دو پنل کنار هم، آرشیوهایی که مثل پوشه باز می‌شوند و پیش‌نمایش با <kbd>Space</kbd>.<br>
  ظاهری شبیه Finder در macOS. از صفر با Rust نوشته شده. متن‌باز.
</p>

<p align="center"><sub>توسعه: <b>CloudBird Technologies</b> · سازنده: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.11 s</h3>برای باز کردن پوشه‌ای با 100,000 فایل<br><sub>0.18 s در اجرای سرد</sub></td>
    <td align="center" width="25%"><h3>12×</h3>کپی سریع‌تر 10,000 فایل کوچک<br><sub>2.4 s، موتور خود Windows: 30 s</sub></td>
    <td align="center" width="25%"><h3>0.01 s</h3>برای فرستادن 20,000 فایل به سطل بازیافت<br><sub>موتور خود Windows: 3.2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>برای جست‌وجوی نام در 2.3 میلیون فایل<br><sub>با نمایه‌ی اختصاصی خودش از درایوهای شما</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="آخرین نسخه" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="دانلودها" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 و 11، x64 و ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="نوشته‌شده با Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="مجوز MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="دانلود برای Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="دانلود برای Windows روی ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="ساخت از کد منبع" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>نصب‌کننده برای Windows 10 و 11، بدون نیاز به دسترسی مدیر. نمی‌خواهید نصب کنید؟ <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">فایل zip قابل‌حمل</a> را بگیرید.</sub>
</p>

> [!NOTE]
> **رابط کاربری فعلاً به زبان اسپانیایی است.** ترجمه‌ی خود برنامه در برنامه است؛ این صفحه به 23 زبان در دسترس است.
> ممکن است Windows SmartScreen بار اول بگوید "Windows از رایانه‌ی شما محافظت کرد"، چون برنامه هنوز امضای دیجیتال ندارد: روی
> **اطلاعات بیشتر** و سپس **در هر صورت اجرا شود** کلیک کنید.

## تازه‌های نسخه‌ی 0.1.12

- **مرتب کردن**: یک دکمه در نوار فرمان فایل‌های پراکنده‌ی یک پوشه را بر اساس نوع در زیرپوشه‌ها می‌چیند (pdf، html، jpg… یا تصاویر، اسناد، کد…).
- **قفسه**: فایل‌ها را از چند پوشه جمع کنید و همه را با هم در پوشه‌ی دیگری بگذارید.
- **قوانین خودکار**: «هر چه به دانلودها می‌رسد، اگر PDF باشد، به اسناد\PDF می‌رود».
- **نسخه‌های قبلی** یک فایل، از کپی‌هایی که Windows خودش نگه می‌دارد.
- **گاوصندوق‌های رمزگذاری‌شده**: پوشه‌ای محافظت‌شده با رمز عبور که مثل هر پوشه‌ی دیگری باز می‌شود.
- <kbd>Win</kbd>+<kbd>E</kbd> در بیلدهای جدید Windows 11 دوباره Lince را باز می‌کند.

فهرست کامل در [CHANGELOG.md](../../CHANGELOG.md) است.

## ویژگی‌ها

### ظاهر و حس Windows 11

زبانه‌ها در بالاترین قسمت پنجره‌اند، نوار ابزار سراسر پنجره را می‌پوشاند و نوار کناری علاقه‌مندی‌ها، درایوها (با نواری که نشان می‌دهد چقدر پر شده‌اند)، شبکه و برچسب‌های رنگی را در خود دارد. حالت روشن، حالت تیره یا هر آنچه Windows استفاده می‌کند.

**نوار آدرس.** روی نام پوشه کلیک کنید (یا <kbd>Ctrl</kbd>+<kbd>L</kbd> را بزنید) و یک مسیر تایپ کنید. پوشه‌های اخیر شما در فهرستی باز می‌شوند و هنگام تایپ، زیرپوشه‌های مطابق پیشنهاد می‌شوند: <kbd>↑</kbd>/<kbd>↓</kbd> برای انتخاب، <kbd>Tab</kbd> برای تکمیل و <kbd>Enter</kbd> برای رفتن. `%VARIABLES%`، مسیرهای شبکه و فرمان‌هایی مثل `cmd` یا `code .` را هم می‌پذیرد.

![نوار آدرس با پوشه‌های اخیر و پیشنهادها](../capturas/barra-direcciones.png)

**نوار فرمان.** پوشه یا سند متنی جدید، برش، کپی، چسباندن، تغییر نام، اشتراک‌گذاری و حذف، به‌همراه منوهای **مرتب‌سازی** و **نما**. آنچه انتخاب می‌کنید کارهای مخصوص خودش را اضافه می‌کند، مثل Windows: *تنظیم به‌عنوان پس‌زمینه‌ی دسکتاپ* و *چرخش به چپ/راست* برای تصاویر، و *استخراج همه* برای آرشیوها.

![نوار فرمان با منوی مرتب‌سازی](../capturas/barra-comandos.png)

### چهار روش برای دیدن یک پوشه

**فهرست** با ستون‌های قابل مرتب‌سازی و تغییر اندازه و پنل جزئیات در سمت راست.

![نمای فهرست با پنل جزئیات](../capturas/principal.png)

**آیکون‌ها** با تصاویر بندانگشتی واقعی: عکس، ویدیو، PDF، اسناد Office و مدل‌های سه‌بعدی. هر فایل آیکون یا تصویر بندانگشتی همیشگی‌اش را نگه می‌دارد و نشان کوچکی در گوشه دارد که با یک نگاه نوعش را می‌گوید (بیش از 1100 پسوند، به سبک Material Icon Theme).

![آیکون‌ها با تصویر بندانگشتی و نشان نوع فایل](../capturas/iconos.png)

**اندازه‌ی آیکون‌ها مثل Windows**: خیلی بزرگ، بزرگ، متوسط و کوچک، از منوی نما، یا هر اندازه‌ای بین آن‌ها با <kbd>Ctrl</kbd> + چرخ ماوس یا لغزنده‌ی نوار وضعیت.

![آیکون‌های خیلی بزرگ و منوی نما](../capturas/tamanos-iconos.png)

**ستون‌ها**، مثل Finder در macOS: هر پوشه در ستون بعدی باز می‌شود و ستون آخر پیش‌نمایش فایل را نشان می‌دهد.

![نمای ستون‌ها با پیش‌نمایش JSON](../capturas/columnas.png)

**گالری**: پیش‌نمایش بزرگ در بالا و نواری از تصاویر بندانگشتی در پایین، برای مرور عکس‌ها با <kbd>←</kbd> و <kbd>→</kbd>.

![نمای گالری](../capturas/galeria.png)

### پیش‌نمایش تقریباً همه‌چیز، بدون باز کردن برنامه‌ای دیگر

پنل جزئیات فایل را نشان می‌دهد و <kbd>Space</kbd> آن را بزرگ باز می‌کند (نگاه سریع، Quick Look). به نصب هیچ برنامه‌ی دیگری نیاز نیست.

**مدل‌های سه‌بعدی** (glTF/GLB، FBX، 3MF، STL و OBJ) با حرکت ماوس روی آن‌ها می‌چرخند. فایل‌های 3MF ساخته‌شده با Bambu Studio، PrusaSlicer یا Cura تصویری را که همراه دارند نشان می‌دهند.

![مدل سه‌بعدی در پنل جزئیات](../capturas/modelo-3d.png)

**PDF** با همه‌ی صفحه‌ها، به‌علاوه‌ی Word، Excel و PowerPoint.

![یک PDF در پنل جزئیات](../capturas/pdf.png)

**ویدیو و صدا** با صدا پخش می‌شوند؛ در نمای آیکون، حرکت ماوس روی یک ویدیو آن را جلو و عقب می‌برد، مثل YouTube.

![یک ویدیو در پنل جزئیات](../capturas/video.png)

**کد با رنگ‌بندی نحوی** (حدود 30 زبان) و متن، در پنل یا با <kbd>Space</kbd>.

![نگاه سریع روی یک فایل JavaScript](../capturas/vista-rapida-codigo.png)

**فونت‌ها** بدون نصب، با نام و سازنده‌شان.

![پیش‌نمایش یک فونت](../capturas/fuente.png)

### آرشیوها مثل پوشه باز می‌شوند

ZIP، RAR، 7z، tar (.tar.gz، .tar.xz، .tar.bz2) و ISO با دوبار کلیک باز می‌شوند و مثل هر پوشه‌ای مرورشان می‌کنید، با تصویر بندانگشتی و پیش‌نمایش در داخلشان. ZIP، 7z و tar را می‌توان از داخل تغییر داد: چسباندن، تغییر نام، حذف یا افزودن پوشه. آرشیوهای رمزدار فقط یک بار رمز را می‌پرسند.

![داخل یک ZIP، با تصاویر بندانگشتی](../capturas/zip.png)

RAR با خواننده‌ای نوشته‌شده به Rust خوانده می‌شود؛ به WinRAR نیازی نیست.

![داخل یک RAR، با پیش‌نمایش کد](../capturas/rar.png)

**فشرده‌سازی** به ZIP یا 7z، با رمز اختیاری AES-256.

![فشرده‌سازی سه عکس](../capturas/comprimir.png)

### جست‌وجو

**جست‌وجوی فوری** در کل درایوها: Lince نمایه‌ی اختصاصی نام فایل‌ها را نگه می‌دارد (مثل Everything) و آن را از ژورنال تغییرات NTFS به‌روز می‌کند. در همین پوشه، در زیرپوشه‌هایش یا همه‌جا جست‌وجو کنید.

![نتایج جست‌وجو](../capturas/buscar.png)

**جست‌وجوی پیشرفته** با دکمه‌ی فیلتر در کادر جست‌وجو (یا <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>): نوع، اندازه، تاریخ، مسیر، متن داخل فایل‌ها و عبارت‌های باقاعده، به‌صورت تراشه‌هایی که رویشان کلیک می‌کنید یا کلمه‌هایی که تایپ می‌کنید (`tipo:imagen tamaño:>60kb`). یک جست‌وجو را ذخیره کنید تا در نوار کناری بماند.

![جست‌وجوی پیشرفته با فیلترها](../capturas/busqueda-avanzada.png)

### ابزارها

همه‌چیز با یک کلیک در منوی **ابزارها** (آچار) در دسترس است و هر کدام یک خط توضیح دارد که می‌گوید چه می‌کند.

![منوی ابزارها](../capturas/herramientas.png)

**دو پنل و مقایسه.** دو پوشه کنار هم (<kbd>Ctrl</kbd>+<kbd>D</kbd>)، برای کپی یا انتقال بین آن‌ها. *مقایسه* آنچه را فقط در یک طرف هست یا متفاوت است علامت می‌زند.

![مقایسه‌ی دو پوشه](../capturas/comparar.png)

**همگام‌سازی** در یک قدم: از چپ به راست، از راست به چپ، دوطرفه یا آینه‌ای. پیش از انجام، نشان می‌دهد چه چیزهایی کپی خواهند شد.

![همگام‌سازی دو پوشه](../capturas/sincronizar.png)

**یافتن فایل‌های تکراری**: فایل‌هایی با نام، اندازه و محتوای یکسان، گروه‌بندی‌شده بر اساس فضایی که پس می‌گیرید. قدیمی‌ترین یا جدیدترین نسخه را نگه دارید و بقیه را به سطل بازیافت بفرستید.

![فایل‌های تکراری](../capturas/duplicados.png)

**نقشه‌ی مصرف دیسک**: مستطیل‌هایی به اندازه‌ی فضایی که اشغال کرده‌اند، رنگ‌شده بر اساس نوع، با راهنما. برای ورود به یک پوشه رویش کلیک کنید.

![نقشه‌ی مصرف دیسک](../capturas/mapa.png)

**اندازه‌ی پوشه‌ها** در صورت نیاز در فهرست (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![اندازه‌ی پوشه‌ها در فهرست](../capturas/tamanos-carpetas.png)

**گوشی از طریق Wi-Fi.** کد QR را با گوشی اسکن کنید و عکس و ویدیو به رایانه بفرستید، یا فایل‌هایی را روی رایانه انتخاب کنید تا روی گوشی دانلودشان کنید. هیچ چیز از اینترنت عبور نمی‌کند و روی گوشی به هیچ برنامه‌ای نیاز نیست.

![دریافت فایل از گوشی](../capturas/telefono.png)

**برچسب‌های رنگی** برای هر فایل یا پوشه، فهرست‌شده در نوار کناری تا همه‌ی فایل‌های دارای یک برچسب را ببینید.

![برچسب‌های رنگی](../capturas/etiquetas.png)

**تغییر نام گروهی** (<kbd>F2</kbd> با چند فایل انتخاب‌شده): یافتن و جایگزینی، افزودن به قبل یا بعد، شماره‌گذاری، با پیش‌نمایش هر نام جدید.

![تغییر نام گروهی](../capturas/renombrar.png)

### مرتب‌سازی و محافظت

**مرتب کردن** (نوار فرمان، کنار مرتب‌سازی و نما): برای هر نوع فایل یک پوشه می‌سازد و فایل‌های پراکنده را به آن منتقل می‌کند، بر اساس پسوند (`pdf`، `html`، `jpg`…) یا بر اساس دسته (تصاویر، اسناد، ویدیوها، کد، مدل‌های سه‌بعدی…). پیش از جابه‌جا شدن هر چیزی همه‌ی پوشه‌ها را می‌بینید، فایل‌هایی که هنوز در حال دانلود یا باز هستند سر جایشان می‌مانند و <kbd>Ctrl</kbd>+<kbd>Z</kbd> همه چیز را برمی‌گرداند.

![مرتب کردن یک پوشه بر اساس نوع فایل](../capturas/organizar.png)

**قفسه** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>، یا فایل‌ها را روی آن بکشید): سینی‌ای برای فایل‌هایی از پوشه‌های مختلف. سپس همه را در پوشه‌ای که در آن هستید کپی یا منتقل کنید، یا همه را با هم به هر برنامه‌ای بکشید.

![قفسه با فایل‌هایی از چند پوشه](../capturas/estante.png)

**قوانین خودکار**: «هر چه به دانلودها می‌رسد، اگر PDF باشد، به اسناد\PDF\\{año} می‌رود». هر فایل وقتی دانلودش تمام شد منتقل می‌شود، چه Lince باز باشد چه در پس‌زمینه؛ یک قانون می‌تواند به‌جای انتقال کپی کند، با بخشی از نام تطبیق دهد و روی چیزهایی که از قبل هست هم اعمال شود. هر انتقال قابل بازگردانی است.

![قوانین خودکار](../capturas/reglas.png)

**گاوصندوق رمزگذاری‌شده** (جدید › گاوصندوق رمزگذاری‌شده): پوشه‌ای محافظت‌شده با رمز عبور که مثل هر پوشه‌ی دیگری باز می‌شود، با پیش‌نمایش، کشیدن و رها کردن و تغییر نام در داخل آن. وقتی بسته است، محتوا و حتی نام فایل‌هایش رمزگذاری شده‌اند (AES-256). وقتی Lince به پس‌زمینه می‌رود خودش بسته می‌شود و فایل‌هایی که از آن باز شده‌اند از پوشه‌ی موقت پاک می‌شوند. یک فایل 7z استاندارد است، پس 7-Zip هم می‌تواند آن را با رمز عبور باز کند.

![داخل یک گاوصندوق باز](../capturas/boveda.png)

**نسخه‌های قبلی** یک فایل (راست‌کلیک › نسخه‌های قبلی): کپی‌هایی که Windows خودش نگه می‌دارد، از تاریخچه‌ی فایل (File History) و اسنپ‌شات‌های درایو. یکی را باز کنید، کنار فایل ذخیره کنید یا بازگردانید (فایل فعلی به سطل بازیافت می‌رود). اگر Windows کپی نگه نمی‌دارد، توضیح می‌دهد چطور تاریخچه‌ی فایل را روشن کنید.

![نسخه‌های قبلی یک فایل](../capturas/versiones.png)

### همه‌ی فرمان‌ها و میان‌برها

**پالت فرمان** (<kbd>Ctrl</kbd>+<kbd>P</kbd>، یا <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> از هر برنامه‌ای): کاری را که می‌خواهید انجام دهید تایپ کنید.

![پالت فرمان](../capturas/paleta.png)

**تنظیمات**: ظاهر، دکمه‌های پنجره در سمت راست یا چپ، آیکون فایل‌ها، نمای پیش‌فرض، جست‌وجو، گوشی و یکپارچگی با Windows.

![تنظیمات](../capturas/ajustes.png)

**همه‌ی میان‌برهای صفحه‌کلید قابل تغییرند** و یک فرمان می‌تواند چند میان‌بر داشته باشد.

![میان‌برهای صفحه‌کلید](../capturas/atajos.png)

### حالت تیره

![حالت تیره](../capturas/oscuro.png)

### و همچنین

- **واگرد و ازنو** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) برای کپی، انتقال، تغییر نام، حذف، پوشه‌های جدید و آرشیوها.
- **صف کپی** با مکث، نمایش سرعت و مدیریت تداخل‌ها.
- **زبانه‌هایی** که می‌توانید سنجاق کنید، نامشان را عوض کنید و جابه‌جایشان کنید، و عقب و جلو با دکمه‌های کناری ماوس.
- **شبکه**: رایانه‌های شبکه‌ی شما و پوشه‌های اشتراکی، یا اتصال به `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **منوی راست‌کلیک کامل Windows** (7-Zip، Git، آنتی‌ویروس، «ارسال به»…) و کشیدن و رها کردن با هر برنامه‌ی دیگر.
- **یکپارچگی با Windows** (اختیاری): «باز کردن در Lince» در منوی راست‌کلیک، <kbd>Win</kbd>+<kbd>E</kbd> و باز کردن همه‌ی پوشه‌ها با Lince Explorer. فقط به `HKEY_CURRENT_USER` دست می‌زند و از تنظیمات قابل بازگردانی است.
- **همیشه آماده**: بستن پنجره آن را با حافظه‌ی بسیار کم پنهان نگه می‌دارد، پس تقریباً بی‌درنگ دوباره باز می‌شود.
- **صفحه‌خوان‌ها** (Narrator، NVDA) می‌توانند رابط کاربری را بخوانند.

## چقدر سریع

اندازه‌گیری‌شده روی یک رایانه (Ryzen، SSD از نوع NVMe، NVIDIA GT 1030، Windows 11)، در برابر موتور خود Windows.

| کار | Lince Explorer | موتور خود Windows |
|---|--:|--:|
| باز کردن پوشه‌ای با 100,000 فایل، برنامه در پس‌زمینه | **112 ms** | |
| باز کردن پوشه‌ای با 100,000 فایل، در اجرای سرد | **179 ms** | |
| کپی 10,000 فایل 4 KB در 100 پوشه | **2.4 s** | 30 s |
| فرستادن 20,000 فایل در 100 پوشه به سطل بازیافت | **9–13 ms** | 3.2 s |
| جست‌وجوی نام در درایوی با 2.3 میلیون مورد | **24 ms** | |
| حافظه با پوشه‌ای 100,000 فایلی باز | **33 MB** | |
| حافظه در حالت پنهان در پس‌زمینه | **5–18 MB** | |

<details>
<summary><b>همه‌ی اندازه‌گیری‌ها و روش انجامشان</b></summary>

#### باز کردن پوشه

زمان از اجرای برنامه تا وقتی که فهرست پوشه ثابت می‌شود: از پنجره هر 25 ms با
`PrintWindow` تصویر گرفته می‌شود و «آماده» آخرین تغییر پیش از 500 ms بدون تغییر است. میانه‌ی سه اجرا پس از یک دور گرم‌کردن.
پنجره / آماده / حافظه (عدد Task Manager). در اجرای سرد نمایه‌ی درایو بارگذاری نمی‌شود.

| در اجرای سرد | Lince Explorer |
|---|---|
| پوشه‌ی خالی | 124 ms / **151 ms** / **21 MB** |
| 1,000 فایل | 120 ms / **154 ms** / **26 MB** |
| 10,000 فایل | 123 ms / **162 ms** / **26 MB** |
| 100,000 فایل | 123 ms / **179 ms** / **33 MB** |

| برنامه از قبل در پس‌زمینه در حال اجرا | Lince Explorer |
|---|---|
| پوشه‌ی خالی | 90 ms / **103 ms** / **5 MB** |
| 1,000 فایل | 94 ms / **107 ms** / **7 MB** |
| 10,000 فایل | 90 ms / **105 ms** / **8 MB** |
| 100,000 فایل | 98 ms / **112 ms** / **18 MB** |

#### کپی و حذف

- 10,000 فایل 4 KB در 100 پوشه، 8 دور متناوب، میانه: Lince Explorer ‏2.42 s، موتور کپی Windows
  (همانی که File Explorer استفاده می‌کند) 29–31 s. فایل‌های کوچک روی SSD هر بار 16 تا، روی دیسک‌های چرخان یکی‌یکی و روی درایوهای شبکه هر بار 4 تا کپی می‌شوند.
- 20,000 فایل در 100 پوشه به سطل بازیافت: 9–13 ms، موتور Windows ‏3.2 s. فایل‌ها با همان قالبی که Windows به کار می‌برد به
  `$Recycle.Bin` همان درایو منتقل می‌شوند، پس سطل بازیافت دسکتاپ آن‌ها را می‌بیند و بازمی‌گرداند.

#### جست‌وجو

- جست‌وجوی نام در کل درایو D: (‏2.29 میلیون مورد) با نمایه: 24 ms. در یک پوشه از C:‏: 8 ms.
- `fecha:hoy` (امروز) در کل رایانه، از ژورنال تغییرات NTFS سه درایو: 4,494 نتیجه در 2 s.
- ساخت نمایه مستقیماً از Master File Table در NTFS: ‏1.57 میلیون مورد روی یک هارد USB در 137 s.

#### چرا این‌قدر سریع است

- پنجره‌ی Direct3D 11 اختصاصی: نخستین فریم را WARP (رندرکننده‌ی پردازنده‌ای Windows، ~10 ms) می‌کشد، در حالی که کارت گرافیک
  در رشته‌ی دیگری راه می‌افتد و یک ثانیه بعد کار را به دست می‌گیرد، بی‌آنکه چیزی روی صفحه تغییر کند.
- آیکون‌ها و نوع فایل‌ها روی دیسک کش می‌شوند، بنابراین نخستین فریم از همان ابتدا کامل است.
- پوشه‌ها با `GetFileInformationByHandleEx` فهرست می‌شوند (100,000 فایل در ~28 ms) و هیچ کار دیسکی هرگز روی رشته‌ی پنجره اجرا نمی‌شود.
- در پس‌زمینه، پوشه‌ای که باز می‌کنید در حالی که پنجره هنوز پنهان است فهرست می‌شود و از پیش کشیده‌شده نمایش داده می‌شود.

</details>

## صفحه‌کلید

<details>
<summary><b>نمایش همه‌ی میان‌برها</b></summary>

همه‌ی میان‌برها را می‌توان در تنظیمات › میان‌برها تغییر داد.

| کلیدها | کاربرد |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> یا <kbd>F1</kbd> | پالت فرمان (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> از هر برنامه‌ای) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | جست‌وجو / جست‌وجوی پیشرفته |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | رفتن به یک پوشه |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | زبانه‌ی جدید / بستن زبانه |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | آیکون، فهرست، ستون‌ها، گالری |
| <kbd>Space</kbd> | نگاه سریع |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | دو پنل / جابه‌جایی بین دو طرف |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | مقایسه / همگام‌سازی دو طرف |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | کپی / انتقال به طرف دیگر |
| <kbd>F2</kbd> | تغییر نام (با چند مورد انتخاب‌شده: تغییر نام گروهی) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | سطل بازیافت / حذف دائمی |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | واگرد / ازنو |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | اندازه‌ی پوشه‌ها / نقشه‌ی مصرف دیسک |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | نمایش موارد پنهان |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | تنظیمات |

</details>

## نصب

**نصب‌کننده:** [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) را دانلود کنید (یا
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) را برای Windows روی ARM) و اجرایش کنید. فقط برای کاربر شما نصب می‌شود، پس دسترسی مدیر نمی‌خواهد
(می‌توانید به‌جای آن «همه‌ی کاربران» را انتخاب کنید)، Lince Explorer را به منوی Start اضافه می‌کند و اجازه می‌دهد یکپارچگی با Windows را
انتخاب کنید: "Open in Lince" در منوی راست‌کلیک، Win+E و باز کردن پوشه‌ها به‌طور پیش‌فرض.
مثل هر برنامه‌ی دیگری از **تنظیمات → برنامه‌ها** حذفش کنید.

**قابل‌حمل:** [فایل zip قابل‌حمل](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)) را دانلود کنید، هر جا خواستید از حالت فشرده خارجش کنید و `lince.exe` را باز کنید.

به Windows 10 یا 11 نیاز دارد. تنظیمات در `%APPDATA%\Lince` و نمایه‌ی جست‌وجو و کش‌ها در `%LOCALAPPDATA%\Lince` نگه‌داری می‌شوند.

Lince Explorer فقط برای Windows است: بر پایه‌ی Direct3D 11، پوسته‌ی Windows، ژورنال NTFS و Master File Table، Media Foundation
و سطل بازیافت ساخته شده است.

<a id="build-from-source"></a>

### ساخت از کد منبع

به [Rust](https://rustup.rs) نسخه‌ی 1.100 یا جدیدتر و ابزارهای ساخت C++ در Visual Studio (زنجیره‌ابزار MSVC در Rust برای پیوند دادن از آن‌ها استفاده می‌کند) نیاز دارید.

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

برای ساخت نصب‌کننده، [Inno Setup](https://jrsoftware.org/isinfo.php) نسخه‌ی 6.7 یا جدیدتر را نصب کنید و این را اجرا کنید:
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (خروجی در `dist\` قرار می‌گیرد).

با push کردن تگی مثل `v0.2.0`، [GitHub Actions](../../.github/workflows/release.yml) آزمون‌ها را اجرا می‌کند، نسخه‌های x64 و ARM64 را می‌سازد و
نصب‌کننده‌ها و فایل‌های zip قابل‌حمل را به انتشار پیوست می‌کند.

<details>
<summary><b>ساختار پروژه</b></summary>

| پوشه | محتوا |
|---|---|
| `src/gfx` | پنجره: winit، egui-winit و یک رندرکننده‌ی Direct3D 11 |
| `src/app` | هر آنچه می‌بینید: زبانه‌ها، نماها، پیش‌نمایش، پالت، تنظیمات، دو پنل، همگام‌سازی، فایل‌های تکراری |
| `src/search` | نمایه‌ی درایو، ژورنال NTFS و جست‌وجو با پیمایش دیسک |
| `src/archive` | ZIP، 7z، RAR، tar و ISO: فهرست کردن، خواندن، استخراج، ویرایش |
| `src/win` | هر چیزی که با Windows حرف می‌زند: فهرست کردن، آیکون‌ها، منوی پوسته، سطل بازیافت، ویدیو، PDF، فونت‌ها، سه‌بعدی |
| `src/core` | منطق خالص با آزمون: مرتب‌سازی طبیعی، پرس‌وجوها، قالب‌ها، تفاوت خط‌به‌خط |
| `vendor/egui-winit` | egui-winit با اصلاحی یک‌خطی تا AltGr متن تایپ کند |

جزئیات بیشتر (به اسپانیایی): [قابلیت‌ها](../../docs/FUNCIONES.md)، [معماری](../../docs/ARQUITECTURA.md)، [کارایی](../../docs/RENDIMIENTO.md).

</details>

## مشارکت

گزارش باگ، ایده و pull request با آغوش باز پذیرفته می‌شود: [CONTRIBUTING.md](../../CONTRIBUTING.md) را ببینید. لطفاً مشکلات امنیتی را به‌صورت خصوصی
و طبق توضیحات [SECURITY.md](../../SECURITY.md) گزارش دهید.

## سپاس

- [egui](https://github.com/emilk/egui)، [winit](https://github.com/rust-windowing/winit)، [windows-rs](https://github.com/microsoft/windows-rs)،
  [zip](https://crates.io/crates/zip)، [sevenz-rust2](https://crates.io/crates/sevenz-rust2)، [rayon](https://crates.io/crates/rayon)
  و بقیه‌ی crateهای موجود در `Cargo.toml`.
- آرشیوهای RAR با [rarchive](https://crates.io/crates/rarchive) (MIT) خوانده می‌شوند؛ یک خواننده‌ی RAR که با Rust نوشته شده است.
- آیکون‌های نوع فایل از [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT) هستند.

## مجوز

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. نام، لوگو و آیکون Lince Explorer در `docs/marca/` و `assets/` قرار دارند.
