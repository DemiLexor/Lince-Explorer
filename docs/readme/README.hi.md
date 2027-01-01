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
  <b>हिंदी</b> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: Windows के लिए एक ओपन-सोर्स फ़ाइल एक्सप्लोरर, Rust में लिखा गया" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Windows के लिए एक फ़ाइल एक्सप्लोरर, जो कभी डिस्क का इंतज़ार नहीं करता।</b><br>
  तुरंत सर्च, टैब, डुअल पेन, फ़ोल्डर की तरह खुलने वाले आर्काइव और <kbd>Space</kbd> दबाते ही प्रीव्यू।<br>
  दिखने में macOS के Finder जैसा। Rust में शुरू से लिखा गया। ओपन सोर्स।
</p>

<p align="center"><sub><b>CloudBird Technologies</b> द्वारा विकसित · <a href="https://github.com/DemiLexor">DemiLexor</a> द्वारा निर्मित</sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.11 s</h3>100,000 फ़ाइलों वाला फ़ोल्डर खोलने में<br><sub>कोल्ड स्टार्ट से 0.18 s</sub></td>
    <td align="center" width="25%"><h3>12×</h3>10,000 छोटी फ़ाइलें तेज़ी से कॉपी<br><sub>2.4 s, Windows का अपना इंजन: 30 s</sub></td>
    <td align="center" width="25%"><h3>0.01 s</h3>20,000 फ़ाइलें रीसायकल बिन में भेजने में<br><sub>Windows का अपना इंजन: 3.2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>23 लाख फ़ाइलों में नाम से सर्च करने में<br><sub>आपकी ड्राइव का अपना इंडेक्स</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="नवीनतम वर्ज़न" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="डाउनलोड" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 और 11, x64 और ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Rust में लिखा गया" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT लाइसेंस" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Windows (x64) के लिए डाउनलोड करें" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="ARM पर Windows (ARM64) के लिए डाउनलोड करें" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="सोर्स से बिल्ड करें" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Windows 10 और 11 के लिए इंस्टॉलर, एडमिनिस्ट्रेटर अधिकारों की ज़रूरत नहीं। इंस्टॉल नहीं करना चाहते? <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">पोर्टेबल zip</a> लें।</sub>
</p>

> [!NOTE]
> **फ़िलहाल इंटरफ़ेस स्पेनिश में है।** ऐप के अनुवाद की योजना है; यह पेज 23 भाषाओं में उपलब्ध है।
> पहली बार Windows SmartScreen "Windows ने आपके PC को सुरक्षित किया" दिखा सकता है, क्योंकि ऐप अभी कोड-साइन नहीं है: पहले
> **अधिक जानकारी** पर, फिर **फिर भी चलाएँ** पर क्लिक करें।

## 0.1.12 में क्या नया है

- **ऑर्गनाइज़**: कमांड बार का एक बटन किसी फ़ोल्डर की बिखरी फ़ाइलों को टाइप के हिसाब से सबफ़ोल्डरों में छाँट देता है (pdf, html, jpg… या इमेज, डॉक्यूमेंट, कोड…)।
- **शेल्फ़**: कई फ़ोल्डरों से फ़ाइलें इकट्ठा करें और सबको एक साथ किसी दूसरे फ़ोल्डर में डाल दें।
- **ऑटोमैटिक नियम**: "Downloads में जो भी आए, अगर वह PDF है, तो Documents\PDF में जाए"।
- किसी फ़ाइल के **पिछले वर्ज़न**, उन कॉपियों से जो Windows पहले से रखता है।
- **एन्क्रिप्टेड वॉल्ट**: पासवर्ड से सुरक्षित फ़ोल्डर जो किसी भी दूसरे फ़ोल्डर की तरह खुलता है।
- Windows 11 के नए बिल्ड पर <kbd>Win</kbd>+<kbd>E</kbd> फिर से Lince खोलता है।

पूरी सूची [CHANGELOG.md](../../CHANGELOG.md) में है।

## फ़ीचर

### Windows 11 जैसा दिखता और चलता है

टैब बिल्कुल ऊपर होते हैं, टूलबार पूरी विंडो में फैला होता है और साइडबार में आपके पसंदीदा, ड्राइव (एक बार के साथ जो दिखाता है कि वे कितनी भरी हैं), नेटवर्क और रंगीन टैग होते हैं। लाइट मोड, डार्क मोड या जो Windows इस्तेमाल करता है।

**एड्रेस बार.** फ़ोल्डर के नाम पर क्लिक करें (या <kbd>Ctrl</kbd>+<kbd>L</kbd> दबाएँ) और कोई पाथ टाइप करें। आपके हाल के फ़ोल्डर नीचे खुल जाते हैं, और टाइप करते समय यह मेल खाने वाले सबफ़ोल्डर सुझाता है: चुनने के लिए <kbd>↑</kbd>/<kbd>↓</kbd>, पूरा करने के लिए <kbd>Tab</kbd>, जाने के लिए <kbd>Enter</kbd>। यह `%VARIABLES%`, नेटवर्क पाथ और `cmd` या `code .` जैसे कमांड भी लेता है।

![हाल के फ़ोल्डर और सुझावों के साथ एड्रेस बार](../capturas/barra-direcciones.png)

**कमांड बार.** नया फ़ोल्डर या टेक्स्ट डॉक्यूमेंट, कट, कॉपी, पेस्ट, रीनेम, शेयर और डिलीट, साथ में **सॉर्ट** और **व्यू** मेन्यू। आप जो चुनते हैं वह अपने ख़ुद के एक्शन जोड़ता है, Windows की तरह: तस्वीरों के लिए *डेस्कटॉप बैकग्राउंड के रूप में सेट करें* और *बाएँ/दाएँ घुमाएँ*, आर्काइव के लिए *सभी एक्सट्रैक्ट करें*।

![सॉर्ट मेन्यू के साथ कमांड बार](../capturas/barra-comandos.png)

### फ़ोल्डर देखने के चार तरीक़े

**लिस्ट**, जिसके कॉलम सॉर्ट और रीसाइज़ किए जा सकते हैं, और दाईं ओर डिटेल्स पैनल।

![डिटेल्स पैनल के साथ लिस्ट व्यू](../capturas/principal.png)

असली थंबनेल वाले **आइकन**: फ़ोटो, वीडियो, PDF, Office डॉक्यूमेंट और 3D मॉडल। हर फ़ाइल अपना सामान्य आइकन या थंबनेल रखती है, और कोने में एक छोटा बैज एक नज़र में उसका टाइप बता देता है (1,100 से ज़्यादा एक्सटेंशन, Material Icon Theme की शैली में)।

![थंबनेल और फ़ाइल टाइप बैज वाले आइकन](../capturas/iconos.png)

**Windows जैसे आइकन साइज़**: बहुत बड़े, बड़े, मध्यम और छोटे, व्यू मेन्यू से, या इनके बीच का कोई भी साइज़ <kbd>Ctrl</kbd> + माउस व्हील से या स्टेटस बार के स्लाइडर से।

![बहुत बड़े आइकन और व्यू मेन्यू](../capturas/tamanos-iconos.png)

**कॉलम**, macOS Finder की तरह: हर फ़ोल्डर अगले कॉलम में खुलता है, और आख़िरी कॉलम फ़ाइल का प्रीव्यू दिखाता है।

![JSON प्रीव्यू के साथ कॉलम व्यू](../capturas/columnas.png)

**गैलरी**: ऊपर बड़ा प्रीव्यू और नीचे थंबनेल की पट्टी, ताकि <kbd>←</kbd> और <kbd>→</kbd> से फ़ोटो देखे जा सकें।

![गैलरी व्यू](../capturas/galeria.png)

### लगभग हर चीज़ का प्रीव्यू, कोई दूसरा ऐप खोले बिना

डिटेल्स पैनल फ़ाइल दिखाता है, और <kbd>Space</kbd> उसे बड़ा खोलता है (क्विक लुक, Quick Look)। कोई दूसरा प्रोग्राम इंस्टॉल करने की ज़रूरत नहीं।

**3D मॉडल** (glTF/GLB, FBX, 3MF, STL और OBJ) उन पर माउस घुमाने से घूमते हैं। Bambu Studio, PrusaSlicer या Cura की 3MF फ़ाइलें अपने अंदर रखी तस्वीर दिखाती हैं।

![डिटेल्स पैनल में 3D मॉडल](../capturas/modelo-3d.png)

हर पेज के साथ **PDF**, साथ में Word, Excel और PowerPoint।

![डिटेल्स पैनल में PDF](../capturas/pdf.png)

**वीडियो और ऑडियो** आवाज़ के साथ चलते हैं; आइकन व्यू में, वीडियो पर माउस घुमाने से वह आगे-पीछे होता है, YouTube की तरह।

![डिटेल्स पैनल में वीडियो](../capturas/video.png)

**सिंटैक्स रंगों वाला कोड** (लगभग 30 भाषाएँ) और टेक्स्ट, पैनल में या <kbd>Space</kbd> से।

![JavaScript फ़ाइल पर क्विक लुक](../capturas/vista-rapida-codigo.png)

बिना इंस्टॉल किए **फ़ॉन्ट**, उनके नाम और लेखक के साथ।

![फ़ॉन्ट का प्रीव्यू](../capturas/fuente.png)

### आर्काइव फ़ोल्डर की तरह खुलते हैं

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) और ISO डबल क्लिक से खुलते हैं और आप उन्हें किसी भी फ़ोल्डर की तरह ब्राउज़ करते हैं, अंदर थंबनेल और प्रीव्यू के साथ। ZIP, 7z और tar को अंदर से बदला जा सकता है: पेस्ट, रीनेम, डिलीट या फ़ोल्डर जोड़ना। पासवर्ड वाले आर्काइव उसे एक बार ही पूछते हैं।

![ZIP के अंदर, थंबनेल के साथ](../capturas/zip.png)

RAR को Rust में लिखा एक रीडर पढ़ता है; WinRAR की ज़रूरत नहीं।

![RAR के अंदर, कोड प्रीव्यू के साथ](../capturas/rar.png)

ZIP या 7z में **कंप्रेस करें**, वैकल्पिक AES-256 पासवर्ड के साथ।

![तीन फ़ोटो कंप्रेस करना](../capturas/comprimir.png)

### सर्च

पूरी ड्राइव में **तुरंत सर्च**: Lince फ़ाइल नामों का अपना इंडेक्स रखता है (Everything की तरह) और उसे NTFS चेंज जर्नल से अपडेट करता है। इस फ़ोल्डर में, इसके सबफ़ोल्डर में या हर जगह सर्च करें।

![सर्च के नतीजे](../capturas/buscar.png)

सर्च बॉक्स के फ़िल्टर बटन से (या <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>) **एडवांस्ड सर्च**: टाइप, साइज़, तारीख़, पाथ, फ़ाइलों के अंदर का टेक्स्ट और रेगुलर एक्सप्रेशन, क्लिक करने वाले चिप के रूप में या टाइप किए शब्दों के रूप में (`tipo:imagen tamaño:>60kb`)। कोई सर्च सेव करें और वह साइडबार में रहती है।

![फ़िल्टर के साथ एडवांस्ड सर्च](../capturas/busqueda-avanzada.png)

### टूल

**टूल** मेन्यू (रिंच) में सब कुछ बस एक क्लिक दूर है, हर एक के साथ एक पंक्ति जो बताती है कि वह क्या करता है।

![टूल मेन्यू](../capturas/herramientas.png)

**डुअल पेन और तुलना.** दो फ़ोल्डर अगल-बगल (<kbd>Ctrl</kbd>+<kbd>D</kbd>), उनके बीच कॉपी या मूव करने के लिए। *तुलना* उन चीज़ों को चिह्नित करती है जो सिर्फ़ एक तरफ़ हैं या अलग हैं।

![दो फ़ोल्डरों की तुलना](../capturas/comparar.png)

एक ही क़दम में **सिंक**: बाएँ से दाएँ, दाएँ से बाएँ, दोनों तरफ़ या मिरर। करने से पहले दिखाता है कि क्या कॉपी होगा।

![दो फ़ोल्डर सिंक करना](../capturas/sincronizar.png)

**डुप्लिकेट खोजक**: एक जैसे नाम, साइज़ और कंटेंट वाली फ़ाइलें, इस हिसाब से ग्रुप की गईं कि आपको कितनी जगह वापस मिलेगी। सबसे पुरानी या सबसे नई कॉपी रखें और बाक़ी को रीसायकल बिन में भेज दें।

![डुप्लिकेट](../capturas/duplicados.png)

**डिस्क उपयोग का नक्शा**: जितनी जगह लेते हैं उतने बड़े आयत, टाइप के हिसाब से रंगे हुए, लेजेंड के साथ। अंदर जाने के लिए किसी फ़ोल्डर पर क्लिक करें।

![डिस्क उपयोग का नक्शा](../capturas/mapa.png)

लिस्ट में ज़रूरत पड़ने पर **फ़ोल्डर साइज़** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>)।

![लिस्ट में फ़ोल्डर साइज़](../capturas/tamanos-carpetas.png)

**Wi-Fi पर फ़ोन.** फ़ोन से QR कोड स्कैन करें और फ़ोटो व वीडियो PC पर भेजें, या PC पर फ़ाइलें चुनें ताकि उन्हें फ़ोन पर डाउनलोड किया जा सके। कुछ भी इंटरनेट से होकर नहीं जाता और फ़ोन पर किसी ऐप की ज़रूरत नहीं।

![फ़ोन से फ़ाइलें लेना](../capturas/telefono.png)

किसी भी फ़ाइल या फ़ोल्डर के लिए **रंगीन टैग**, साइडबार में सूचीबद्ध, ताकि किसी टैग वाली सभी फ़ाइलें देखी जा सकें।

![रंगीन टैग](../capturas/etiquetas.png)

**बल्क रीनेम** (कई फ़ाइलें चुनकर <kbd>F2</kbd>): ढूँढें और बदलें, पहले या बाद में जोड़ें, नंबर लगाएँ, हर नए नाम के प्रीव्यू के साथ।

![बल्क रीनेम](../capturas/renombrar.png)

### व्यवस्थित करें और सुरक्षित रखें

**ऑर्गनाइज़** (कमांड बार में, सॉर्ट और व्यू के पास): हर फ़ाइल टाइप के लिए एक फ़ोल्डर बनाता है और बिखरी फ़ाइलों को उसमें ले जाता है, एक्सटेंशन के हिसाब से (`pdf`, `html`, `jpg`…) या श्रेणी के हिसाब से (इमेज, डॉक्यूमेंट, वीडियो, कोड, 3D मॉडल…)। कुछ भी हिलने से पहले आप हर फ़ोल्डर देख लेते हैं, जो फ़ाइलें अभी डाउनलोड हो रही हैं या खुली हैं वे अपनी जगह रहती हैं, और <kbd>Ctrl</kbd>+<kbd>Z</kbd> सब कुछ वापस कर देता है।

![फ़ाइल टाइप के हिसाब से फ़ोल्डर ऑर्गनाइज़ करना](../capturas/organizar.png)

**शेल्फ़** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>, या फ़ाइलें उस पर ड्रैग करें): अलग-अलग फ़ोल्डरों की फ़ाइलों के लिए एक ट्रे। फिर उन सबको उस फ़ोल्डर में कॉपी या मूव करें जिसमें आप हैं, या सबको एक साथ किसी भी ऐप में ड्रैग करें।

![कई फ़ोल्डरों की फ़ाइलों वाला शेल्फ़](../capturas/estante.png)

**ऑटोमैटिक नियम**: "Downloads में जो भी आए, अगर वह PDF है, तो Documents\PDF\\{año} में जाए"। हर फ़ाइल डाउनलोड पूरा होने पर मूव की जाती है, चाहे Lince खुला हो या बैकग्राउंड में; कोई नियम मूव की जगह कॉपी भी कर सकता है, नाम के किसी हिस्से से मैच कर सकता है, और पहले से मौजूद फ़ाइलों पर भी लागू किया जा सकता है। हर मूव को अनडू किया जा सकता है।

![ऑटोमैटिक नियम](../capturas/reglas.png)

**एन्क्रिप्टेड वॉल्ट** (नया › एन्क्रिप्टेड वॉल्ट): पासवर्ड से सुरक्षित फ़ोल्डर जो किसी भी दूसरे फ़ोल्डर की तरह खुलता है, अंदर प्रीव्यू, ड्रैग एंड ड्रॉप और रीनेम के साथ। बंद होने पर उसका कंटेंट और यहाँ तक कि फ़ाइलों के नाम भी एन्क्रिप्टेड रहते हैं (AES-256)। Lince के बैकग्राउंड में जाने पर यह अपने आप बंद हो जाता है, और इससे खोली गई फ़ाइलें टेम्परेरी फ़ोल्डर से मिटा दी जाती हैं। यह एक सामान्य 7z फ़ाइल है, इसलिए 7-Zip भी इसे पासवर्ड से खोल सकता है।

![खुले वॉल्ट के अंदर](../capturas/boveda.png)

किसी फ़ाइल के **पिछले वर्ज़न** (राइट-क्लिक › पिछले वर्ज़न): वे कॉपियाँ जो Windows पहले से रखता है, File History और वॉल्यूम स्नैपशॉट से। किसी एक को खोलें, फ़ाइल के बगल में सेव करें, या रिस्टोर करें (मौजूदा फ़ाइल रीसायकल बिन में चली जाती है)। अगर Windows कॉपियाँ नहीं रख रहा, तो यह बताता है कि File History कैसे चालू करें।

![किसी फ़ाइल के पिछले वर्ज़न](../capturas/versiones.png)

### हर कमांड और शॉर्टकट

**कमांड पैलेट** (<kbd>Ctrl</kbd>+<kbd>P</kbd>, या किसी भी ऐप से <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>): जो करना है वह टाइप करें।

![कमांड पैलेट](../capturas/paleta.png)

**सेटिंग्स**: दिखावट, विंडो बटन दाईं या बाईं ओर, फ़ाइल आइकन, डिफ़ॉल्ट व्यू, सर्च, फ़ोन और Windows इंटीग्रेशन।

![सेटिंग्स](../capturas/ajustes.png)

**हर कीबोर्ड शॉर्टकट बदला जा सकता है**, और एक कमांड के कई शॉर्टकट हो सकते हैं।

![कीबोर्ड शॉर्टकट](../capturas/atajos.png)

### डार्क मोड

![डार्क मोड](../capturas/oscuro.png)

### और भी

- कॉपी, मूव, रीनेम, डिलीट, नए फ़ोल्डर और आर्काइव के लिए **अनडू और रीडू** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>)।
- पॉज़, स्पीड और टकराव संभालने वाली **कॉपी क़तार**।
- **टैब** जिन्हें पिन, रीनेम और आगे-पीछे किया जा सकता है, और माउस के साइड बटन से पीछे और आगे।
- **नेटवर्क**: आपके नेटवर्क के कंप्यूटर और शेयर किए गए फ़ोल्डर, या `\\server` से कनेक्ट करें (<kbd>Ctrl</kbd>+<kbd>K</kbd>)।
- **Windows का पूरा कॉन्टेक्स्ट मेन्यू** (7-Zip, Git, एंटीवायरस, "Send to"…) और हर दूसरे ऐप के साथ ड्रैग एंड ड्रॉप।
- **Windows इंटीग्रेशन** (वैकल्पिक): कॉन्टेक्स्ट मेन्यू में "Lince में खोलें", <kbd>Win</kbd>+<kbd>E</kbd>, और हर फ़ोल्डर को Lince Explorer से खोलना। यह सिर्फ़ `HKEY_CURRENT_USER` को छूता है और सेटिंग्स से वापस लिया जा सकता है।
- **हमेशा तैयार**: विंडो बंद करने पर यह बहुत कम मेमोरी के साथ छिपा रहता है, इसलिए लगभग तुरंत दोबारा खुल जाता है।
- **स्क्रीन रीडर** (Narrator, NVDA) इंटरफ़ेस पढ़ सकते हैं।

## कितना तेज़

एक PC (Ryzen, NVMe SSD, NVIDIA GT 1030, Windows 11) पर मापा गया, Windows के अपने इंजन से तुलना करके।

| काम | Lince Explorer | Windows का अपना इंजन |
|---|--:|--:|
| 100,000 फ़ाइलों वाला फ़ोल्डर खोलना, ऐप बैकग्राउंड में | **112 ms** | |
| 100,000 फ़ाइलों वाला फ़ोल्डर खोलना, कोल्ड स्टार्ट से | **179 ms** | |
| 100 फ़ोल्डरों में 4 KB की 10,000 फ़ाइलें कॉपी करना | **2.4 s** | 30 s |
| 100 फ़ोल्डरों की 20,000 फ़ाइलें रीसायकल बिन में भेजना | **9–13 ms** | 3.2 s |
| 23 लाख एंट्री वाली ड्राइव में नाम से सर्च | **24 ms** | |
| 100,000 फ़ाइलों वाला फ़ोल्डर खुला होने पर मेमोरी | **33 MB** | |
| बैकग्राउंड में छिपे होने पर मेमोरी | **5–18 MB** | |

<details>
<summary><b>हर माप, और वह कैसे लिया गया</b></summary>

#### फ़ोल्डर खोलना

ऐप शुरू होने से लेकर फ़ोल्डर की लिस्ट स्थिर होने तक का समय: विंडो को हर 25 ms पर
`PrintWindow` से कैप्चर किया जाता है और "तैयार" वह आख़िरी बदलाव है जिसके बाद 500 ms तक कोई बदलाव न हो। वार्म-अप के बाद तीन रन का मीडियन।
विंडो / तैयार / मेमोरी (Task Manager का आंकड़ा)। कोल्ड स्टार्ट के दौरान ड्राइव इंडेक्स लोड नहीं किया जाता।

| कोल्ड स्टार्ट से | Lince Explorer |
|---|---|
| ख़ाली फ़ोल्डर | 124 ms / **151 ms** / **21 MB** |
| 1,000 फ़ाइलें | 120 ms / **154 ms** / **26 MB** |
| 10,000 फ़ाइलें | 123 ms / **162 ms** / **26 MB** |
| 100,000 फ़ाइलें | 123 ms / **179 ms** / **33 MB** |

| ऐप पहले से बैकग्राउंड में चल रहा हो | Lince Explorer |
|---|---|
| ख़ाली फ़ोल्डर | 90 ms / **103 ms** / **5 MB** |
| 1,000 फ़ाइलें | 94 ms / **107 ms** / **7 MB** |
| 10,000 फ़ाइलें | 90 ms / **105 ms** / **8 MB** |
| 100,000 फ़ाइलें | 98 ms / **112 ms** / **18 MB** |

#### कॉपी करना और डिलीट करना

- 100 फ़ोल्डरों में 4 KB की 10,000 फ़ाइलें, 8 बारी-बारी राउंड, मीडियन: Lince Explorer 2.42 s, Windows का कॉपी इंजन
  (जिसे File Explorer इस्तेमाल करता है) 29–31 s। छोटी फ़ाइलें SSD पर एक बार में 16, घूमने वाली डिस्क पर एक-एक करके और नेटवर्क ड्राइव पर एक बार में 4 कॉपी होती हैं।
- 100 फ़ोल्डरों की 20,000 फ़ाइलें रीसायकल बिन में: 9–13 ms, Windows का इंजन 3.2 s। फ़ाइलें ड्राइव के
  `$Recycle.Bin` में उसी फ़ॉर्मेट में ले जाई जाती हैं जो Windows इस्तेमाल करता है, इसलिए डेस्कटॉप का रीसायकल बिन उन्हें देखता है और रिस्टोर कर सकता है।

#### सर्च

- इंडेक्स के साथ पूरी D: ड्राइव (22.9 लाख एंट्री) में नाम से: 24 ms। C: के एक फ़ोल्डर के अंदर: 8 ms।
- पूरे PC पर `fecha:hoy` (आज), तीन ड्राइव के NTFS चेंज जर्नल से: 2 s में 4,494 नतीजे।
- सीधे NTFS Master File Table से इंडेक्स बनाना: एक USB हार्ड डिस्क पर 15.7 लाख एंट्री 137 s में।

#### यह इतना तेज़ कैसे है

- अपनी Direct3D 11 विंडो: पहला फ़्रेम WARP (Windows का CPU रेंडरर, ~10 ms) बनाता है, जबकि ग्राफ़िक्स कार्ड
  दूसरे थ्रेड में शुरू होता है, और एक सेकंड बाद कार्ड काम संभाल लेता है, स्क्रीन पर कुछ बदले बिना।
- आइकन और फ़ाइल टाइप डिस्क पर कैश होते हैं, इसलिए पहला फ़्रेम पहले से पूरा होता है।
- फ़ोल्डर `GetFileInformationByHandleEx` से लिस्ट होते हैं (~28 ms में 100,000 फ़ाइलें), और विंडो के थ्रेड पर कभी कोई डिस्क का काम नहीं चलता।
- बैकग्राउंड में, आप जो फ़ोल्डर खोलते हैं वह विंडो के छिपे रहते ही लिस्ट हो जाता है और पहले से बना हुआ दिखता है।

</details>

## कीबोर्ड

<details>
<summary><b>सभी शॉर्टकट दिखाएँ</b></summary>

हर शॉर्टकट सेटिंग्स › शॉर्टकट में बदला जा सकता है।

| कीज़ | क्या करती हैं |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> या <kbd>F1</kbd> | कमांड पैलेट (किसी भी ऐप से <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | सर्च / एडवांस्ड सर्च |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | किसी फ़ोल्डर पर जाएँ |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | नया टैब / टैब बंद करें |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | आइकन, लिस्ट, कॉलम, गैलरी |
| <kbd>Space</kbd> | क्विक लुक |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | डुअल पेन / साइड बदलें |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | दोनों साइड की तुलना / सिंक |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | दूसरी साइड में कॉपी / मूव |
| <kbd>F2</kbd> | रीनेम (कई चुने हों तो: बल्क रीनेम) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | रीसायकल बिन / हमेशा के लिए डिलीट |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | अनडू / रीडू |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | फ़ोल्डर साइज़ / डिस्क उपयोग का नक्शा |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | छिपे आइटम दिखाएँ |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | सेटिंग्स |

</details>

## इंस्टॉल

**इंस्टॉलर:** [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (या ARM पर Windows के लिए
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe)) डाउनलोड करें और चलाएँ। यह सिर्फ़ आपके यूज़र के लिए इंस्टॉल होता है, इसलिए एडमिनिस्ट्रेटर
अधिकार नहीं माँगता (चाहें तो इसकी जगह "सभी यूज़र" चुन सकते हैं), Lince Explorer को Start मेन्यू में जोड़ता है और Windows इंटीग्रेशन
चुनने देता है: राइट-क्लिक मेन्यू में "Open in Lince", Win+E और फ़ोल्डरों को डिफ़ॉल्ट रूप से खोलना।
इसे किसी भी दूसरे ऐप की तरह **सेटिंग्स → ऐप्स** से हटाएँ।

**पोर्टेबल:** [पोर्टेबल zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)) डाउनलोड करें, इसे कहीं भी अनज़िप करें और `lince.exe` खोलें।

इसके लिए Windows 10 या 11 चाहिए। सेटिंग्स `%APPDATA%\Lince` में और सर्च इंडेक्स व कैश `%LOCALAPPDATA%\Lince` में रहते हैं।

Lince Explorer सिर्फ़ Windows के लिए है: यह Direct3D 11, Windows शेल, NTFS जर्नल और Master File Table, Media Foundation
और रीसायकल बिन पर बना है।

<a id="build-from-source"></a>

### सोर्स से बिल्ड करें

आपको [Rust](https://rustup.rs) 1.100 या उससे नया और Visual Studio के C++ बिल्ड टूल (Rust का MSVC टूलचेन लिंकिंग के लिए इनका उपयोग करता है) चाहिए।

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

इंस्टॉलर बिल्ड करने के लिए [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 या उससे नया इंस्टॉल करें और यह चलाएँ:
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (आउटपुट `dist\` में जाता है)।

`v0.2.0` जैसा टैग push करने पर [GitHub Actions](../../.github/workflows/release.yml) टेस्ट चलाता है, x64 और ARM64 बिल्ड करता है और
इंस्टॉलर व पोर्टेबल zip फ़ाइलें रिलीज़ में जोड़ देता है।

<details>
<summary><b>प्रोजेक्ट की संरचना</b></summary>

| फ़ोल्डर | इसमें क्या है |
|---|---|
| `src/gfx` | विंडो: winit, egui-winit और एक Direct3D 11 रेंडरर |
| `src/app` | जो कुछ भी आप देखते हैं: टैब, व्यू, प्रीव्यू, पैलेट, सेटिंग्स, डुअल पेन, सिंक, डुप्लिकेट |
| `src/search` | ड्राइव इंडेक्स, NTFS जर्नल और डिस्क पर चलकर सर्च |
| `src/archive` | ZIP, 7z, RAR, tar और ISO: लिस्टिंग, पढ़ना, एक्सट्रैक्ट करना, एडिट करना |
| `src/win` | Windows से बात करने वाली हर चीज़: लिस्टिंग, आइकन, शेल मेन्यू, रीसायकल बिन, वीडियो, PDF, फ़ॉन्ट, 3D |
| `src/core` | टेस्ट के साथ शुद्ध लॉजिक: नेचुरल सॉर्ट, क्वेरी, फ़ॉर्मेट, लाइन डिफ़ |
| `vendor/egui-winit` | egui-winit, एक लाइन के फ़िक्स के साथ ताकि AltGr से टेक्स्ट टाइप हो |

ज़्यादा जानकारी (स्पेनिश में): [फ़ीचर](../../docs/FUNCIONES.md), [आर्किटेक्चर](../../docs/ARQUITECTURA.md), [परफ़ॉर्मेंस](../../docs/RENDIMIENTO.md)।

</details>

## योगदान

बग रिपोर्ट, आइडिया और pull request का स्वागत है: [CONTRIBUTING.md](../../CONTRIBUTING.md) देखें। सुरक्षा से जुड़ी समस्याएँ कृपया निजी तौर पर
रिपोर्ट करें, जैसा [SECURITY.md](../../SECURITY.md) में बताया गया है।

## धन्यवाद

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  और `Cargo.toml` के बाक़ी crates।
- RAR आर्काइव [rarchive](https://crates.io/crates/rarchive) (MIT) से पढ़े जाते हैं, जो Rust में लिखा गया RAR रीडर है।
- फ़ाइल-प्रकार के आइकन [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT) से हैं।

## लाइसेंस

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies। Lince Explorer का नाम, लोगो और आइकन `docs/marca/` और `assets/` में हैं।
