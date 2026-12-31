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

## 0.1.0 में क्या नया है

पहली सार्वजनिक रिलीज़:

- पूरी ड्राइव में **तुरंत सर्च**, अपने नाम-इंडेक्स के साथ जो NTFS चेंज जर्नल से अपडेट रहता है, साथ में फ़िल्टर (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, `re:` रेगुलर एक्सप्रेशन) और सेव की गई सर्च।
- **चार व्यू**: थंबनेल वाले आइकन, लिस्ट, कॉलम और गैलरी, साथ में टैब, साइडबार, रंगीन टैग और लाइट या डार्क मोड।
- साइड पैनल में **प्रीव्यू** और <kbd>Space</kbd> पर क्विक लुक: तस्वीरें, आवाज़ के साथ वीडियो और ऑडियो, PDF, Word, Excel और PowerPoint, **सिंटैक्स रंगों वाला कोड**, बिना इंस्टॉल किए **फ़ॉन्ट** और **3D मॉडल** (STL और OBJ) जो माउस हिलाने पर घूमते हैं।
- **फ़ोल्डर जैसे आर्काइव**: ZIP, 7z, RAR, tar और ISO। ZIP, 7z और tar को अंदर से एडिट किया जा सकता है; AES-256 पासवर्ड के साथ ZIP या 7z बनाएँ।
- दो फ़ोल्डरों की तुलना के लिए **डुअल पेन** और उन्हें **एक ही क़दम में सिंक करना** (एक दिशा में, उलटी दिशा में, दोनों दिशाओं में या मिरर)।
- पॉज़, स्पीड और टकराव संभालने वाली **कॉपी क़तार**, और लगभग हर चीज़ के लिए **अनडू** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>)।
- **डुप्लिकेट खोजक**, **डिस्क उपयोग का नक्शा** और लोकल नेटवर्क पर QR कोड से **फ़ोन पर और फ़ोन से फ़ाइलें भेजना**।
- **हर कीबोर्ड शॉर्टकट बदला जा सकता है**, और स्क्रीन रीडर (Narrator, NVDA) इंटरफ़ेस पढ़ सकते हैं।

पूरी सूची [CHANGELOG.md](../../CHANGELOG.md) में है।

## स्क्रीनशॉट

| | |
|---|---|
| ![प्रीव्यू के साथ लिस्ट](../../docs/capturas/principal.png) प्रीव्यू पैनल के साथ **लिस्ट** | ![थंबनेल वाले आइकन](../../docs/capturas/iconos.png) थंबनेल वाले **आइकन** |
| ![गैलरी](../../docs/capturas/galeria.png) **गैलरी**: बड़ा प्रीव्यू और थंबनेल की एक पट्टी | ![कॉलम](../../docs/capturas/columnas.png) **कॉलम**, Finder की तरह |
| ![कोड के साथ डार्क मोड](../../docs/capturas/oscuro-codigo.png) **डार्क मोड** और रंगीन कोड | ![क्विक लुक](../../docs/capturas/vista-rapida-codigo.png) <kbd>Space</kbd> पर **क्विक लुक** |
| ![3D मॉडल](../../docs/capturas/modelo-3d.png) माउस से घूमने वाले **3D मॉडल** | ![वीडियो](../../docs/capturas/video.png) माउस हिलाकर आगे-पीछे होने वाला **वीडियो** |
| ![तुलना](../../docs/capturas/comparar.png) दो फ़ोल्डरों की तुलना करता **डुअल पेन** | ![सिंक](../../docs/capturas/sincronizar.png) एक क़दम में **सिंक** |
| ![डुप्लिकेट](../../docs/capturas/duplicados.png) नाम, साइज़ और कंटेंट से **डुप्लिकेट** | ![डिस्क मैप](../../docs/capturas/mapa.png) **डिस्क उपयोग का नक्शा** |
| ![कमांड पैलेट](../../docs/capturas/paleta.png) **कमांड पैलेट** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![शॉर्टकट](../../docs/capturas/atajos.png) **बदले जा सकने वाले शॉर्टकट** |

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

## यह क्या करता है

- **ब्राउज़िंग.** टैब जिन्हें पिन, रीनेम और आगे-पीछे किया जा सकता है, माउस के साइड बटन से पीछे और आगे, डुअल पेन, आइकन, लिस्ट, कॉलम
  और गैलरी, प्रीव्यू पैनल, रंगीन टैग, "यह PC", रीसायकल बिन और नेटवर्क शेयर।
- **सर्च.** आपकी ड्राइव का नाम-इंडेक्स (Everything की तरह), जो NTFS जर्नल से अपडेट रहता है, टाइप, साइज़,
  तारीख़, पाथ, कंटेंट और रेगुलर एक्सप्रेशन के फ़िल्टर के साथ, और साइडबार में सेव की गई सर्च।
- **फ़ाइलें.** अनडू और रीडू, प्रीव्यू के साथ बल्क रीनेम, ज़रूरत पड़ने पर फ़ोल्डर साइज़, Windows का पूरा कॉन्टेक्स्ट मेन्यू, हर दूसरे ऐप के साथ
  ड्रैग एंड ड्रॉप, और पॉज़ व टकराव संभालने वाली कॉपी क़तार।
- **आर्काइव.** ZIP, 7z, RAR, tar और ISO फ़ोल्डर की तरह खुलते हैं; ZIP, 7z और tar को अंदर से एडिट किया जा सकता है।
- **टूल.** दो फ़ोल्डरों की तुलना और सिंक, डुप्लिकेट ढूँढना, डिस्क उपयोग का नक्शा, और Wi-Fi पर फ़ोन पर और फ़ोन से फ़ाइलें भेजना।
- **Windows.** वैकल्पिक रूप से कॉन्टेक्स्ट मेन्यू में "Lince में खोलें", <kbd>Win</kbd>+<kbd>E</kbd>, और हर फ़ोल्डर को Lince
  Explorer से खोलना। यह सिर्फ़ `HKEY_CURRENT_USER` को छूता है और सेटिंग्स से वापस लिया जा सकता है।
- **बैकग्राउंड.** विंडो बंद करने पर यह बहुत कम मेमोरी के साथ छिपा रहता है, इसलिए लगभग तुरंत दोबारा खुल जाता है।

<details>
<summary><b>कीबोर्ड</b></summary>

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
