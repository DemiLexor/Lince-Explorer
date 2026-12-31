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
  <b>العربية</b> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: مستكشف ملفات مفتوح المصدر لنظام Windows، مكتوب بلغة Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>مستكشف ملفات لنظام Windows لا ينتظر القرص أبدًا.</b><br>
  بحث فوري، وعلامات تبويب، ولوحتان متجاورتان، وأرشيفات تُفتح كأنها مجلدات، ومعاينة بضغطة <kbd>Space</kbd>.<br>
  يشبه Finder في macOS. مكتوب من الصفر بلغة Rust. مفتوح المصدر.
</p>

<p align="center"><sub>تطوير <b>CloudBird Technologies</b> · إنشاء <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.11 s</h3>لفتح مجلد فيه 100,000 ملف<br><sub>0.18 s عند التشغيل البارد</sub></td>
    <td align="center" width="25%"><h3>12×</h3>أسرع في نسخ 10,000 ملف صغير<br><sub>2.4 s، ومحرك Windows المدمج: 30 s</sub></td>
    <td align="center" width="25%"><h3>0.01 s</h3>لنقل 20,000 ملف إلى سلة المحذوفات<br><sub>محرك Windows المدمج: 3.2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>للبحث بالاسم بين 2.3 مليون ملف<br><sub>بفهرس خاص به لأقراصك</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="أحدث إصدار" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="التنزيلات" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 و11، x64 وARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="مكتوب بلغة Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="رخصة MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="تنزيل لنظام Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="تنزيل لنظام Windows على ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="البناء من المصدر" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>مثبّت لنظامي Windows 10 و11، دون الحاجة إلى صلاحيات المسؤول. تفضّل عدم التثبيت؟ نزّل <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">ملف zip المحمول</a>.</sub>
</p>

> [!NOTE]
> **الواجهة باللغة الإسبانية حاليًا.** ترجمة التطبيق نفسه مخطط لها؛ أما هذه الصفحة فمتاحة بـ 23 لغة.
> قد يعرض Windows SmartScreen في المرة الأولى رسالة "قام Windows بحماية الكمبيوتر"، لأن التطبيق غير موقّع رقميًا بعد: انقر
> **مزيد من المعلومات**، ثم **تشغيل على أي حال**.

## الجديد في 0.1.0

أول إصدار عام:

- **بحث فوري** في أقراص كاملة بفهرس أسماء خاص به، يُحدَّث باستمرار عبر سجل تغييرات NTFS، مع عوامل تصفية (`tipo:imagen`، `tamaño:>100mb`، `fecha:7d`، `contiene:"text"`، والتعابير النمطية `re:`) وعمليات بحث محفوظة.
- **أربعة أنماط عرض**: أيقونات بصور مصغّرة، وقائمة، وأعمدة، ومعرض، مع علامات تبويب وشريط جانبي ووسوم ملوّنة ووضع فاتح أو داكن.
- **معاينة** في اللوحة الجانبية ونظرة سريعة بضغطة <kbd>Space</kbd>: الصور، والفيديو والصوت مع الصوت، وPDF، وWord، وExcel، وPowerPoint، و**الشيفرة بألوان الصياغة**، و**الخطوط** دون تثبيتها، و**النماذج ثلاثية الأبعاد** (STL وOBJ) التي تدور مع حركة الفأرة.
- **الأرشيفات كمجلدات**: ZIP و7z وRAR وtar وISO. يمكن تعديل ZIP و7z وtar من الداخل، وإنشاء ZIP أو 7z بكلمات مرور AES-256.
- **لوحتان متجاورتان** لمقارنة مجلدين و**مزامنتهما بخطوة واحدة** (في اتجاه واحد، أو في الاتجاه المعاكس، أو في الاتجاهين، أو نسخة مطابقة).
- **قائمة انتظار للنسخ** مع الإيقاف المؤقت والسرعة ومعالجة التعارضات، و**تراجع** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) عن كل شيء تقريبًا.
- **البحث عن الملفات المكررة**، و**خريطة استخدام القرص**، و**إرسال الملفات من هاتفك وإليه** عبر الشبكة المحلية برمز QR.
- **يمكن تغيير كل اختصارات لوحة المفاتيح**، ويمكن لقارئات الشاشة (Narrator وNVDA) قراءة الواجهة.

القائمة الكاملة في [CHANGELOG.md](../../CHANGELOG.md).

## لقطات الشاشة

| | |
|---|---|
| ![قائمة مع معاينة](../../docs/capturas/principal.png) **قائمة** مع لوحة المعاينة | ![أيقونات بصور مصغّرة](../../docs/capturas/iconos.png) **أيقونات** بصور مصغّرة |
| ![المعرض](../../docs/capturas/galeria.png) **المعرض**: معاينة كبيرة وشريط من الصور المصغّرة | ![الأعمدة](../../docs/capturas/columnas.png) **أعمدة**، كما في Finder |
| ![الوضع الداكن مع شيفرة](../../docs/capturas/oscuro-codigo.png) **الوضع الداكن** وشيفرة ملوّنة | ![النظرة السريعة](../../docs/capturas/vista-rapida-codigo.png) **نظرة سريعة** بضغطة <kbd>Space</kbd> |
| ![نموذج ثلاثي الأبعاد](../../docs/capturas/modelo-3d.png) **نماذج ثلاثية الأبعاد** تدور مع الفأرة | ![فيديو](../../docs/capturas/video.png) **فيديو** تتنقّل فيه بتحريك الفأرة |
| ![المقارنة](../../docs/capturas/comparar.png) **لوحتان متجاورتان** تقارنان مجلدين | ![المزامنة](../../docs/capturas/sincronizar.png) **مزامنة** بخطوة واحدة |
| ![الملفات المكررة](../../docs/capturas/duplicados.png) **الملفات المكررة** حسب الاسم والحجم والمحتوى | ![خريطة القرص](../../docs/capturas/mapa.png) **خريطة استخدام القرص** |
| ![لوحة الأوامر](../../docs/capturas/paleta.png) **لوحة الأوامر** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![الاختصارات](../../docs/capturas/atajos.png) **اختصارات قابلة للتخصيص** |

## ما مدى سرعته

قيس على جهاز واحد (Ryzen، وSSD من نوع NVMe، وNVIDIA GT 1030، وWindows 11)، مقارنةً بمحرك Windows المدمج.

| المهمة | Lince Explorer | محرك Windows المدمج |
|---|--:|--:|
| فتح مجلد فيه 100,000 ملف، والتطبيق في الخلفية | **112 ms** | |
| فتح مجلد فيه 100,000 ملف، من تشغيل بارد | **179 ms** | |
| نسخ 10,000 ملف بحجم 4 KB في 100 مجلد | **2.4 s** | 30 s |
| نقل 20,000 ملف في 100 مجلد إلى سلة المحذوفات | **9–13 ms** | 3.2 s |
| البحث بالاسم في قرص فيه 2.3 مليون عنصر | **24 ms** | |
| الذاكرة مع فتح مجلد فيه 100,000 ملف | **33 MB** | |
| الذاكرة وهو مخفي في الخلفية | **5–18 MB** | |

<details>
<summary><b>كل القياسات، وكيف أُجريت</b></summary>

#### فتح مجلد

الوقت من تشغيل التطبيق حتى تستقر قائمة المجلد: تُلتقط النافذة باستخدام
`PrintWindow` كل 25 ms، و"الجاهزية" هي آخر تغيير قبل 500 ms بلا تغييرات. الوسيط لثلاث محاولات بعد إحماء.
النافذة / الجاهزية / الذاكرة (الرقم الذي يعرضه مدير المهام). لا يُحمَّل فهرس الأقراص أثناء التشغيل البارد.

| من تشغيل بارد | Lince Explorer |
|---|---|
| مجلد فارغ | 124 ms / **151 ms** / **21 MB** |
| 1,000 ملف | 120 ms / **154 ms** / **26 MB** |
| 10,000 ملف | 123 ms / **162 ms** / **26 MB** |
| 100,000 ملف | 123 ms / **179 ms** / **33 MB** |

| التطبيق يعمل مسبقًا في الخلفية | Lince Explorer |
|---|---|
| مجلد فارغ | 90 ms / **103 ms** / **5 MB** |
| 1,000 ملف | 94 ms / **107 ms** / **7 MB** |
| 10,000 ملف | 90 ms / **105 ms** / **8 MB** |
| 100,000 ملف | 98 ms / **112 ms** / **18 MB** |

#### النسخ والحذف

- 10,000 ملف بحجم 4 KB في 100 مجلد، 8 جولات متناوبة، الوسيط: Lince Explorer ‏2.42 s، ومحرك النسخ في Windows
  (الذي يستخدمه مستكشف الملفات) 29–31 s. تُنسخ الملفات الصغيرة 16 ملفًا في المرة على أقراص SSD، وملفًا واحدًا في المرة على الأقراص الدوّارة، و4 في المرة على أقراص الشبكة.
- 20,000 ملف في 100 مجلد إلى سلة المحذوفات: 9–13 ms، ومحرك Windows ‏3.2 s. تُنقل الملفات إلى المجلد
  `$Recycle.Bin` في القرص بالتنسيق نفسه الذي يستخدمه Windows، فتراها سلة المحذوفات على سطح المكتب وتستعيدها.

#### البحث

- بالاسم في كامل القرص D: (‏2.29 مليون عنصر) باستخدام الفهرس: 24 ms. داخل مجلد واحد في C:‏: 8 ms.
- `fecha:hoy` (اليوم) على الجهاز كله، من سجل تغييرات NTFS لثلاثة أقراص: 4,494 نتيجة في 2 s.
- بناء الفهرس مباشرة من جدول الملفات الرئيسي (Master File Table) في NTFS: ‏1.57 مليون عنصر على قرص صلب USB في 137 s.

#### لماذا هو سريع إلى هذا الحد

- نافذة Direct3D 11 خاصة به: يرسم WARP الإطار الأول (عارض Windows على المعالج، ~10 ms) بينما تبدأ بطاقة الرسومات
  في خيط آخر، ثم تتولى البطاقة المهمة بعد ثانية دون أن يتغير شيء على الشاشة.
- الأيقونات وأنواع الملفات مخزّنة مؤقتًا على القرص، لذا يكون الإطار الأول مكتملًا من البداية.
- تُسرد المجلدات باستخدام `GetFileInformationByHandleEx` (‏100,000 ملف في ~28 ms)، ولا يجري أي عمل على القرص في خيط النافذة أبدًا.
- في الخلفية، يُسرد المجلد الذي تفتحه والنافذة لا تزال مخفية، ثم تظهر وقد رُسمت مسبقًا.

</details>

## ماذا يفعل

- **التصفح.** علامات تبويب يمكنك تثبيتها وإعادة تسميتها وترتيبها، والرجوع والتقدم بأزرار الفأرة الجانبية، ولوحتان متجاورتان، وأيقونات وقائمة وأعمدة
  ومعرض، ولوحة معاينة، ووسوم ملوّنة، و"هذا الكمبيوتر"، وسلة المحذوفات، ومشاركات الشبكة.
- **البحث.** فهرس أسماء لأقراصك (مثل Everything)، يُحدَّث باستمرار عبر سجل NTFS، مع عوامل تصفية حسب النوع والحجم
  والتاريخ والمسار والمحتوى والتعابير النمطية، وعمليات بحث محفوظة في الشريط الجانبي.
- **الملفات.** تراجع وإعادة، وإعادة تسمية جماعية مع معاينة، وأحجام المجلدات عند الطلب، وقائمة السياق الكاملة في Windows، والسحب والإفلات مع
  أي تطبيق آخر، وقائمة انتظار للنسخ مع الإيقاف المؤقت ومعالجة التعارضات.
- **الأرشيفات.** ZIP و7z وRAR وtar وISO تُفتح كأنها مجلدات؛ ويمكن تعديل ZIP و7z وtar من الداخل.
- **الأدوات.** مقارنة مجلدين ومزامنتهما، والبحث عن الملفات المكررة، وخريطة استخدام القرص، وإرسال الملفات من هاتفك وإليه عبر Wi-Fi.
- **Windows.** اختياريًا: "فتح في Lince" في قائمة السياق، و<kbd>Win</kbd>+<kbd>E</kbd>، وفتح كل المجلدات باستخدام Lince
  Explorer. لا يمس إلا `HKEY_CURRENT_USER`، ويمكن التراجع عن ذلك من الإعدادات.
- **الخلفية.** إغلاق النافذة يبقيه مخفيًا بذاكرة قليلة جدًا، فيُفتح من جديد على الفور تقريبًا.

<details>
<summary><b>لوحة المفاتيح</b></summary>

يمكن تغيير كل اختصار من الإعدادات › الاختصارات.

| المفاتيح | وظيفتها |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> أو <kbd>F1</kbd> | لوحة الأوامر (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> من أي تطبيق) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | البحث / البحث المتقدم |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | الانتقال إلى مجلد |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | علامة تبويب جديدة / إغلاق علامة التبويب |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | أيقونات، قائمة، أعمدة، معرض |
| <kbd>Space</kbd> | نظرة سريعة |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | لوحتان متجاورتان / التبديل بين الجانبين |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | مقارنة / مزامنة الجانبين |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | نسخ / نقل إلى الجانب الآخر |
| <kbd>F2</kbd> | إعادة التسمية (عند تحديد عدة عناصر: إعادة تسمية جماعية) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | سلة المحذوفات / حذف نهائي |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | تراجع / إعادة |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | أحجام المجلدات / خريطة استخدام القرص |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | إظهار العناصر المخفية |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | الإعدادات |

</details>

## التثبيت

**المثبّت:** نزّل [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (أو
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) لـ Windows على ARM) وشغّله. يثبّت البرنامج لمستخدمك فقط، لذا لا يطلب صلاحيات المسؤول
(ويمكنك اختيار "جميع المستخدمين" بدلًا من ذلك)، ويضيف Lince Explorer إلى قائمة ابدأ، ويتيح لك اختيار التكامل مع Windows:
"Open in Lince" في قائمة النقر بزر الماوس الأيمن، وWin+E، وفتح المجلدات افتراضيًا.
أزِله من **الإعدادات → التطبيقات** مثل أي تطبيق آخر.

**النسخة المحمولة:** نزّل [ملف zip المحمول](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip))، وفك ضغطه في أي مكان وافتح `lince.exe`.

يتطلب Windows 10 أو 11. تُحفظ الإعدادات في `%APPDATA%\Lince`، أما فهرس البحث والذاكرة المؤقتة ففي `%LOCALAPPDATA%\Lince`.

Lince Explorer مخصص لـ Windows فقط: فهو مبني على Direct3D 11، وواجهة Windows (shell)، وسجل NTFS وجدول الملفات الرئيسي، وMedia Foundation
وسلة المحذوفات.

<a id="build-from-source"></a>

### البناء من المصدر

تحتاج إلى [Rust](https://rustup.rs) الإصدار 1.100 أو أحدث، وأدوات بناء C++ من Visual Studio (تستخدمها سلسلة أدوات MSVC الخاصة بـ Rust في الربط).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

لبناء المثبّت، ثبّت [Inno Setup](https://jrsoftware.org/isinfo.php) الإصدار 6.7 أو أحدث وشغّل
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (يُحفظ الناتج في `dist\`).

دفع وسم مثل `v0.2.0` يجعل [GitHub Actions](../../.github/workflows/release.yml) يشغّل الاختبارات، ويبني x64 وARM64، ويرفق
المثبّتات وملفات zip المحمولة بالإصدار.

<details>
<summary><b>بنية المشروع</b></summary>

| المجلد | محتواه |
|---|---|
| `src/gfx` | النافذة: winit وegui-winit وعارض Direct3D 11 |
| `src/app` | كل ما تراه: علامات التبويب، وأنماط العرض، والمعاينة، ولوحة الأوامر، والإعدادات، واللوحتان المتجاورتان، والمزامنة، والملفات المكررة |
| `src/search` | فهرس الأقراص، وسجل NTFS، والبحث بالمرور على القرص |
| `src/archive` | ZIP و7z وRAR وtar وISO: السرد والقراءة والاستخراج والتعديل |
| `src/win` | كل ما يتواصل مع Windows: السرد، والأيقونات، وقائمة shell، وسلة المحذوفات، والفيديو، وPDF، والخطوط، والنماذج ثلاثية الأبعاد |
| `src/core` | منطق خالص مع اختبارات: الترتيب الطبيعي، والاستعلامات، والتنسيقات، وفروق الأسطر |
| `vendor/egui-winit` | egui-winit مع إصلاح من سطر واحد ليكتب AltGr النص |

مزيد من التفاصيل (بالإسبانية): [الميزات](../../docs/FUNCIONES.md)، [البنية](../../docs/ARQUITECTURA.md)، [الأداء](../../docs/RENDIMIENTO.md).

</details>

## المساهمة

نرحب بتقارير الأخطاء والأفكار وطلبات السحب: راجع [CONTRIBUTING.md](../../CONTRIBUTING.md). يُرجى الإبلاغ عن الثغرات الأمنية بشكل خاص
كما هو موضح في [SECURITY.md](../../SECURITY.md).

## شكر

- [egui](https://github.com/emilk/egui)، [winit](https://github.com/rust-windowing/winit)، [windows-rs](https://github.com/microsoft/windows-rs)،
  [zip](https://crates.io/crates/zip)، [sevenz-rust2](https://crates.io/crates/sevenz-rust2)، [rayon](https://crates.io/crates/rayon)
  وبقية الحزم (crates) في `Cargo.toml`.
- تُقرأ أرشيفات RAR باستخدام [rarchive](https://crates.io/crates/rarchive) (MIT)، وهو قارئ RAR مكتوب بلغة Rust.
- أيقونات أنواع الملفات من [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## الرخصة

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. اسم Lince Explorer وشعاره وأيقونته موجودة في `docs/marca/` و`assets/`.
