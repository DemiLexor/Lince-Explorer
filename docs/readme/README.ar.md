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

## الجديد في 0.1.13

- **Lince Mini**: اضغط <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> في أي تطبيق، وابحث عن ملف واسحبه مباشرةً إلى Premiere أو Blender أو محرر التعليمات البرمجية لديك.
- **إجراءات تناسب ما تحدده**: الصور (التحويل، وتغيير الحجم، والضغط، والبيانات الوصفية، والمقارنة)، والأرشيفات (عرض ما بداخلها، والاستخراج هنا، والفحص)، ومشاريع التعليمات البرمجية (الطرفية، والمحرر، وحالة Git والتغييرات).
- **هوية المجلد**: امنح المجلد لونه وشارته وأيقونته وخلفيته الخاصة.

القائمة الكاملة في [CHANGELOG.md](../../CHANGELOG.md).

## الميزات

### مظهر Windows 11 وإحساسه

علامات التبويب في أعلى النافذة تمامًا، وشريط الأدوات يمتد على عرض النافذة، والشريط الجانبي يضم مفضلاتك، والأقراص (مع شريط يبيّن مدى امتلائها)، والشبكة، والوسوم الملوّنة. وضع فاتح، أو داكن، أو ما يستخدمه Windows.

**شريط العنوان.** انقر اسم المجلد (أو اضغط <kbd>Ctrl</kbd>+<kbd>L</kbd>) واكتب مسارًا. تظهر مجلداتك الأخيرة في قائمة منسدلة، وأثناء الكتابة يقترح المجلدات الفرعية المطابقة: <kbd>↑</kbd>/<kbd>↓</kbd> للاختيار، و<kbd>Tab</kbd> للإكمال، و<kbd>Enter</kbd> للانتقال. ويقبل أيضًا `%VARIABLES%` ومسارات الشبكة وأوامر مثل `cmd` أو `code .`.

![شريط العنوان مع المجلدات الأخيرة والاقتراحات](../capturas/barra-direcciones.png)

**شريط الأوامر.** مجلد أو مستند نصي جديد، وقص، ونسخ، ولصق، وإعادة تسمية، ومشاركة، وحذف، إضافةً إلى قائمتي **فرز** و**عرض**. وما تحدده يضيف إجراءاته الخاصة، كما في Windows: *تعيين كخلفية لسطح المكتب* و*تدوير لليسار/لليمين* للصور، و*استخراج الكل* للأرشيفات.

![شريط الأوامر مع قائمة الفرز](../capturas/barra-comandos.png)

### أربع طرق لعرض مجلد

**قائمة** بأعمدة قابلة للفرز وتغيير الحجم، ولوحة التفاصيل على اليمين.

![عرض القائمة مع لوحة التفاصيل](../capturas/principal.png)

**أيقونات** بصور مصغّرة حقيقية: الصور، والفيديو، وPDF، ومستندات Office، والنماذج ثلاثية الأبعاد. يحتفظ كل ملف بأيقونته المعتادة أو بصورته المصغّرة، مع شارة صغيرة في الزاوية تخبرك بنوعه من نظرة واحدة (أكثر من 1100 امتداد، بأسلوب Material Icon Theme).

![أيقونات بصور مصغّرة وشارات نوع الملف](../capturas/iconos.png)

**أحجام أيقونات كما في Windows**: كبيرة جدًا، وكبيرة، ومتوسطة، وصغيرة، من قائمة العرض، أو أي حجم بينها بـ <kbd>Ctrl</kbd> + عجلة الفأرة أو بشريط التمرير في شريط الحالة.

![أيقونات كبيرة جدًا وقائمة العرض](../capturas/tamanos-iconos.png)

**أعمدة**، كما في Finder على macOS: يُفتح كل مجلد في العمود التالي، ويعرض العمود الأخير معاينة الملف.

![عرض الأعمدة مع معاينة ملف JSON](../capturas/columnas.png)

**معرض**: معاينة كبيرة في الأعلى وشريط من الصور المصغّرة في الأسفل، لتتصفح الصور بـ <kbd>←</kbd> و<kbd>→</kbd>.

![عرض المعرض](../capturas/galeria.png)

### معاينة كل شيء تقريبًا، دون فتح تطبيق آخر

تعرض لوحة التفاصيل الملف، و<kbd>Space</kbd> تفتحه بحجم كبير (نظرة سريعة، Quick Look). لا حاجة إلى تثبيت أي برنامج آخر.

**النماذج ثلاثية الأبعاد** (glTF/GLB وFBX و3MF وSTL وOBJ) تدور مع تحريك الفأرة فوقها. وملفات 3MF من Bambu Studio أو PrusaSlicer أو Cura تعرض الصورة التي تحملها.

![نموذج ثلاثي الأبعاد في لوحة التفاصيل](../capturas/modelo-3d.png)

**PDF** بكل صفحاته، إضافةً إلى Word وExcel وPowerPoint.

![ملف PDF في لوحة التفاصيل](../capturas/pdf.png)

**الفيديو والصوت** يُشغَّلان بالصوت؛ وفي عرض الأيقونات، يكفي تحريك الفأرة فوق الفيديو للتنقل فيه، كما في YouTube.

![فيديو في لوحة التفاصيل](../capturas/video.png)

**الشيفرة بألوان الصياغة** (نحو 30 لغة) والنصوص، في اللوحة أو بـ <kbd>Space</kbd>.

![نظرة سريعة على ملف JavaScript](../capturas/vista-rapida-codigo.png)

**الخطوط** دون تثبيتها، مع اسمها ومصممها.

![معاينة خط](../capturas/fuente.png)

### الأرشيفات تُفتح كأنها مجلدات

ZIP وRAR و7z وtar (.tar.gz و.tar.xz و.tar.bz2) وISO تُفتح بنقرة مزدوجة وتتصفحها كأي مجلد، مع صور مصغّرة ومعاينات في داخلها. ويمكن تعديل ZIP و7z وtar من الداخل: لصق، أو إعادة تسمية، أو حذف، أو إضافة مجلد. والأرشيفات المحمية بكلمة مرور تطلبها مرة واحدة.

![داخل ملف ZIP، مع صور مصغّرة](../capturas/zip.png)

يُقرأ RAR بقارئ مكتوب بلغة Rust؛ لا حاجة إلى WinRAR.

![داخل ملف RAR، مع معاينة شيفرة](../capturas/rar.png)

**الضغط** إلى ZIP أو 7z، مع كلمة مرور AES-256 اختيارية.

![ضغط ثلاث صور](../capturas/comprimir.png)

### البحث

**بحث فوري** في أقراص كاملة: يحتفظ Lince بفهرسه الخاص لأسماء الملفات (مثل Everything) ويحدّثه من سجل تغييرات NTFS. ابحث في هذا المجلد، أو في مجلداته الفرعية، أو في كل مكان.

![نتائج البحث](../capturas/buscar.png)

**بحث متقدم** بزر التصفية في مربع البحث (أو <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>): النوع، والحجم، والتاريخ، والمسار، والنص داخل الملفات، والتعابير النمطية، على شكل رقائق تنقرها أو كلمات تكتبها (`tipo:imagen tamaño:>60kb`). احفظ عملية بحث فتبقى في الشريط الجانبي.

![بحث متقدم مع عوامل التصفية](../capturas/busqueda-avanzada.png)

### الأدوات

كل شيء على بُعد نقرة واحدة في قائمة **الأدوات** (المفتاح الإنجليزي)، ولكل أداة سطر يشرح ما تفعله.

![قائمة الأدوات](../capturas/herramientas.png)

**لوحتان متجاورتان ومقارنة.** مجلدان جنبًا إلى جنب (<kbd>Ctrl</kbd>+<kbd>D</kbd>)، للنسخ أو النقل بينهما. و*المقارنة* تميّز ما يوجد في جانب واحد فقط أو ما يختلف.

![مقارنة مجلدين](../capturas/comparar.png)

**المزامنة** بخطوة واحدة: من اليسار إلى اليمين، أو من اليمين إلى اليسار، أو في الاتجاهين، أو نسخة مطابقة. تعرض ما سيُنسخ قبل تنفيذه.

![مزامنة مجلدين](../capturas/sincronizar.png)

**البحث عن الملفات المكررة**: ملفات بالاسم والحجم والمحتوى نفسه، مجمّعة حسب المساحة التي ستستعيدها. احتفظ بالنسخة الأقدم أو الأحدث وأرسل البقية إلى سلة المحذوفات.

![الملفات المكررة](../capturas/duplicados.png)

**خريطة استخدام القرص**: مستطيلات بحجم ما تشغله، ملوّنة حسب النوع، مع مفتاح للألوان. انقر مجلدًا للدخول إليه.

![خريطة استخدام القرص](../capturas/mapa.png)

**أحجام المجلدات** عند الطلب في القائمة (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![أحجام المجلدات في القائمة](../capturas/tamanos-carpetas.png)

**الهاتف عبر Wi-Fi.** امسح رمز QR بهاتفك وأرسل الصور والفيديوهات إلى الكمبيوتر، أو اختر ملفات على الكمبيوتر لتنزيلها على الهاتف. لا شيء يمر عبر الإنترنت، ولا حاجة إلى أي تطبيق على الهاتف.

![استلام ملفات من الهاتف](../capturas/telefono.png)

**وسوم ملوّنة** لأي ملف أو مجلد، مدرجة في الشريط الجانبي لرؤية كل الملفات التي تحمل وسمًا معيّنًا.

![الوسوم الملوّنة](../capturas/etiquetas.png)

**إعادة تسمية جماعية** (<kbd>F2</kbd> مع تحديد عدة ملفات): بحث واستبدال، وإضافة قبل الاسم أو بعده، وترقيم، مع معاينة لكل اسم جديد.

![إعادة تسمية جماعية](../capturas/renombrar.png)

### الترتيب والحماية

**التنظيم** (في شريط الأوامر، بجانب فرز وعرض): ينشئ مجلدًا لكل نوع من الملفات وينقل إليه الملفات المتفرقة، حسب الامتداد (`pdf` و`html` و`jpg`…) أو حسب الفئة (صور، ومستندات، ومقاطع فيديو، وتعليمات برمجية، ونماذج ثلاثية الأبعاد…). ترى كل مجلد قبل أن يُنقل أي شيء، والملفات التي لا تزال قيد التنزيل أو المفتوحة تبقى في مكانها، و<kbd>Ctrl</kbd>+<kbd>Z</kbd> يعيد كل شيء كما كان.

![تنظيم مجلد حسب نوع الملف](../capturas/organizar.png)

**الرف** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>، أو اسحب الملفات إليه): صينية لملفات من مجلدات مختلفة. بعدها انسخها أو انقلها كلها إلى المجلد الذي أنت فيه، أو اسحبها معًا إلى أي تطبيق.

![الرف مع ملفات من عدة مجلدات](../capturas/estante.png)

**قواعد تلقائية**: "كل ما يصل إلى التنزيلات، إن كان PDF، يذهب إلى المستندات\PDF\\{año}". يُنقل كل ملف عند اكتمال تنزيله، سواء كان Lince مفتوحًا أو يعمل في الخلفية؛ ويمكن للقاعدة أيضًا أن تنسخ بدل أن تنقل، وأن تطابق جزءًا من الاسم، وأن تُطبَّق على ما هو موجود بالفعل. ويمكن التراجع عن كل عملية نقل.

![القواعد التلقائية](../capturas/reglas.png)

**خزنة مشفّرة** (جديد › خزنة مشفّرة): مجلد محمي بكلمة مرور يُفتح مثل أي مجلد آخر، مع المعاينات والسحب والإفلات وإعادة التسمية داخله. وهي مغلقة، تكون محتوياتها وحتى أسماء ملفاتها مشفّرة (AES-256). تُغلق تلقائيًا عندما ينتقل Lince إلى الخلفية، وتُمسح الملفات المفتوحة منها من المجلد المؤقت. إنها ملف 7z قياسي، لذا يستطيع 7-Zip أيضًا فتحها بكلمة المرور.

![داخل خزنة مفتوحة](../capturas/boveda.png)

**الإصدارات السابقة** من الملف (النقر بزر الماوس الأيمن › الإصدارات السابقة): النسخ التي يحتفظ بها Windows أصلًا، من محفوظات الملفات ولقطات وحدة التخزين. افتح إحداها، أو احفظها بجانب الملف، أو استعِدها (ويذهب الملف الحالي إلى سلة المحذوفات). وإذا لم يكن Windows يحتفظ بنسخ، يشرح التطبيق كيفية تشغيل محفوظات الملفات.

![الإصدارات السابقة من ملف](../capturas/versiones.png)

### Lince Mini

اضغط <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> وأنت تحرّر فيديو أو تصمّم نموذجًا في Blender أو تكتب تعليمات برمجية: تظهر نافذة صغيرة من Lince بجانب مؤشر الماوس، فوق كل شيء. اكتب للبحث عن ملف (أو تصفّح من الرف ومجلداتك الأخيرة والأماكن) واسحبه مباشرةً إلى التطبيق الذي كنت تستخدمه. دون التبديل بين النوافذ، ودون فتح المستكشف بالكامل، ودون أن تفقد تركيزك. <kbd>Ctrl</kbd>+نقرة يحدد عدة ملفات لسحبها معًا، و<kbd>Enter</kbd> يفتح، و<kbd>Ctrl</kbd>+<kbd>Enter</kbd> يعرض الملف في Lince الكامل، و<kbd>Esc</kbd> أو النقر في أي مكان آخر يعيد كل شيء كما كان.

![Lince Mini](../capturas/mini.png)

### إجراءات تناسب ما تحدده

النقر بزر الماوس الأيمن (أو الزر الذي يظهر في شريط الأوامر) يضع في الأعلى ما يناسب التحديد، دون قوائم فرعية ودون خيارات لا تنطبق عليه:

- **الصور**: التحويل إلى PNG أو JPG أو WebP أو BMP أو TIFF أو GIF؛ وتغيير الحجم بنسبة مئوية أو إلى حجم أقصى؛ والضغط بصيغة JPG؛ وتعديل العنوان والمؤلفين والوسوم والتعليقات والتقييم؛ وإزالة بيانات الكاميرا وGPS وغيرها من البيانات الوصفية دون إعادة الضغط؛ ومقارنة صورتين جنبًا إلى جنب. يُنشأ دائمًا ملف جديد بجانب الأصلي، و<kbd>Ctrl</kbd>+<kbd>Z</kbd> يحذفه.
- **الأرشيفات**: عرض ما بداخلها، والاستخراج هنا (دون مجلد إضافي)، والاستخراج إلى مجلد، والتحقق من أن لا شيء فيها تالف.
- **مشاريع التعليمات البرمجية** (Rust وNode.js وPython و.NET وGo وUnity… أو أي مستودع Git): فتح طرفية، وفتح المجلد في VS Code أو Cursor أو VSCodium أو Zed، وعرض حالة Git (الفرع، والملفات المتغيّرة، وآخر إيداع) والتغييرات، بالألوان.

![إجراءات الصور في شريط الأوامر](../capturas/acciones-imagen.png)

![تغيير حجم ثلاث صور دفعة واحدة](../capturas/redimensionar.png)

![إجراءات الأرشيف](../capturas/acciones-zip.png)

![تغييرات Git في مشروع](../capturas/git.png)

### مجلداتك على طريقتك

**تخصيص المجلد** (النقر بزر الماوس الأيمن على مجلد): لون، وشارة (صور، موسيقى، تعليمات برمجية، Git، Blender، قفل…)، وصورتك الخاصة كأيقونة، ولون أو صورة كخلفية عند فتحه. يحتفظ Lince بهذا بنفسه، لذا يعمل على أي محرك أقراص، ولا يلمس المجلد ولا ملف `desktop.ini` الخاص به، ويتبع المجلد عندما تعيد تسميته.

![مجلدات بألوانها وشاراتها الخاصة](../capturas/identidad.png)

![تخصيص المجلد](../capturas/personalizar.png)

![مجلد بخلفيته الخاصة](../capturas/fondo.png)

### كل الأوامر والاختصارات

**لوحة الأوامر** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): اكتب ما تريد فعله.

![لوحة الأوامر](../capturas/paleta.png)

**الإعدادات**: المظهر، وأزرار النافذة على اليمين أو اليسار، وأيقونات الملفات، والعرض الافتراضي، والبحث، والهاتف، والتكامل مع Windows.

![الإعدادات](../capturas/ajustes.png)

**يمكن تغيير كل اختصار من اختصارات لوحة المفاتيح**، ويمكن أن يكون للأمر الواحد عدة اختصارات.

![اختصارات لوحة المفاتيح](../capturas/atajos.png)

### الوضع الداكن

![الوضع الداكن](../capturas/oscuro.png)

### وأيضًا

- **تراجع وإعادة** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) للنسخ والنقل وإعادة التسمية والحذف والمجلدات الجديدة والأرشيفات.
- **قائمة انتظار للنسخ** مع الإيقاف المؤقت والسرعة ومعالجة التعارضات.
- **علامات تبويب** يمكنك تثبيتها وإعادة تسميتها وترتيبها، والرجوع والتقدم بأزرار الفأرة الجانبية.
- **الشبكة**: أجهزة الكمبيوتر على شبكتك والمجلدات المشتركة، أو الاتصال بـ `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **قائمة السياق الكاملة في Windows** (7-Zip وGit ومضاد الفيروسات و"إرسال إلى"…) والسحب والإفلات مع أي تطبيق آخر.
- **التكامل مع Windows** (اختياري): "فتح في Lince" في قائمة السياق، و<kbd>Win</kbd>+<kbd>E</kbd>، وفتح كل المجلدات باستخدام Lince Explorer. لا يمس إلا `HKEY_CURRENT_USER`، ويمكن التراجع عن ذلك من الإعدادات.
- **جاهز دائمًا**: إغلاق النافذة يبقيه مخفيًا بذاكرة قليلة جدًا، فيُفتح من جديد على الفور تقريبًا.
- **قارئات الشاشة** (Narrator وNVDA) يمكنها قراءة الواجهة.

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

## لوحة المفاتيح

<details>
<summary><b>عرض كل الاختصارات</b></summary>

يمكن تغيير كل اختصار من الإعدادات › الاختصارات.

| المفاتيح | وظيفتها |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> أو <kbd>F1</kbd> | لوحة الأوامر |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Lince Mini، من أي تطبيق |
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
