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
  <b>ગુજરાતી</b> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: Windows માટે ઓપન-સોર્સ ફાઇલ એક્સપ્લોરર, Rust માં લખાયેલું" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Windows માટેનું એક ફાઇલ એક્સપ્લોરર, જે ક્યારેય ડિસ્કની રાહ જોતું નથી.</b><br>
  તરત શોધ, ટૅબ, ડ્યુઅલ પેન, ફોલ્ડરની જેમ ખૂલતા આર્કાઇવ અને <kbd>Space</kbd> દબાવતાં જ પ્રિવ્યૂ.<br>
  દેખાવમાં macOS ના Finder જેવું. Rust માં શરૂઆતથી લખાયેલું. ઓપન સોર્સ.
</p>

<p align="center"><sub><b>CloudBird Technologies</b> દ્વારા વિકસિત · <a href="https://github.com/DemiLexor">DemiLexor</a> દ્વારા નિર્મિત</sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.11 s</h3>100,000 ફાઇલોવાળું ફોલ્ડર ખોલવામાં<br><sub>કોલ્ડ સ્ટાર્ટથી 0.18 s</sub></td>
    <td align="center" width="25%"><h3>12×</h3>10,000 નાની ફાઇલોની ઝડપી કૉપી<br><sub>2.4 s, Windows નું પોતાનું એન્જિન: 30 s</sub></td>
    <td align="center" width="25%"><h3>0.01 s</h3>20,000 ફાઇલો રિસાયકલ બિનમાં મોકલવામાં<br><sub>Windows નું પોતાનું એન્જિન: 3.2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>23 લાખ ફાઇલોમાં નામથી શોધવામાં<br><sub>તમારી ડ્રાઇવનો પોતાનો ઇન્ડેક્સ</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="નવીનતમ વર્ઝન" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="ડાઉનલોડ" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 અને 11, x64 અને ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Rust માં લખાયેલું" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT લાઇસન્સ" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Windows (x64) માટે ડાઉનલોડ કરો" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="ARM પર Windows (ARM64) માટે ડાઉનલોડ કરો" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="સોર્સમાંથી બિલ્ડ કરો" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Windows 10 અને 11 માટે ઇન્સ્ટોલર, ઍડમિનિસ્ટ્રેટર અધિકારોની જરૂર નથી. ઇન્સ્ટોલ નથી કરવું? <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">પોર્ટેબલ zip</a> લો.</sub>
</p>

> [!NOTE]
> **હાલમાં ઇન્ટરફેસ સ્પેનિશમાં છે.** ઍપના પોતાના અનુવાદોનું આયોજન છે; આ પેજ 23 ભાષાઓમાં ઉપલબ્ધ છે.
> પહેલી વાર Windows SmartScreen "Windows એ તમારા PC નું રક્ષણ કર્યું" કહી શકે છે, કારણ કે ઍપ હજી કોડ-સાઇન થયેલી નથી: પહેલા
> **વધુ માહિતી** પર, પછી **કોઈપણ રીતે ચલાવો** પર ક્લિક કરો.

## 0.1.0 માં નવું શું છે

પહેલું જાહેર રિલીઝ:

- આખી ડ્રાઇવમાં **તરત શોધ**, પોતાના નામ-ઇન્ડેક્સ સાથે જે NTFS ચેન્જ જર્નલથી અપડેટ રહે છે, સાથે ફિલ્ટર (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, `re:` રેગ્યુલર એક્સપ્રેશન) અને સેવ કરેલી શોધ.
- **ચાર વ્યૂ**: થંબનેલવાળા આઇકન, લિસ્ટ, કૉલમ અને ગૅલરી, સાથે ટૅબ, સાઇડબાર, રંગીન ટૅગ અને લાઇટ કે ડાર્ક મોડ.
- સાઇડ પેનલમાં **પ્રિવ્યૂ** અને <kbd>Space</kbd> પર ક્વિક લુક: ફોટા, અવાજ સાથે વીડિયો અને ઑડિયો, PDF, Word, Excel અને PowerPoint, **સિન્ટેક્સ રંગોવાળો કોડ**, ઇન્સ્ટોલ કર્યા વિના **ફૉન્ટ** અને માઉસ ફેરવતાં ફરતા **3D મૉડલ** (STL અને OBJ).
- **ફોલ્ડર જેવા આર્કાઇવ**: ZIP, 7z, RAR, tar અને ISO. ZIP, 7z અને tar અંદરથી જ એડિટ કરી શકાય છે; AES-256 પાસવર્ડ સાથે ZIP કે 7z બનાવો.
- બે ફોલ્ડરની સરખામણી માટે **ડ્યુઅલ પેન** અને તેમને **એક જ પગલામાં સિંક** (એક દિશામાં, ઊલટી દિશામાં, બંને દિશામાં કે મિરર).
- પૉઝ, સ્પીડ અને કૉન્ફ્લિક્ટ સંભાળતી **કૉપી કતાર**, અને લગભગ દરેક વસ્તુ માટે **અનડુ** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>).
- **ડુપ્લિકેટ શોધક**, **ડિસ્ક વપરાશનો નકશો** અને લોકલ નેટવર્ક પર QR કોડથી **ફોન પર અને ફોનમાંથી ફાઇલો મોકલવી**.
- **દરેક કીબોર્ડ શૉર્ટકટ બદલી શકાય છે**, અને સ્ક્રીન રીડર (Narrator, NVDA) ઇન્ટરફેસ વાંચી શકે છે.

આખી યાદી [CHANGELOG.md](../../CHANGELOG.md) માં છે.

## સ્ક્રીનશૉટ

| | |
|---|---|
| ![પ્રિવ્યૂ સાથે લિસ્ટ](../../docs/capturas/principal.png) પ્રિવ્યૂ પેન સાથે **લિસ્ટ** | ![થંબનેલવાળા આઇકન](../../docs/capturas/iconos.png) થંબનેલવાળા **આઇકન** |
| ![ગૅલરી](../../docs/capturas/galeria.png) **ગૅલરી**: મોટો પ્રિવ્યૂ અને થંબનેલની પટ્ટી | ![કૉલમ](../../docs/capturas/columnas.png) **કૉલમ**, Finder ની જેમ |
| ![કોડ સાથે ડાર્ક મોડ](../../docs/capturas/oscuro-codigo.png) **ડાર્ક મોડ** અને રંગીન કોડ | ![ક્વિક લુક](../../docs/capturas/vista-rapida-codigo.png) <kbd>Space</kbd> પર **ક્વિક લુક** |
| ![3D મૉડલ](../../docs/capturas/modelo-3d.png) માઉસ સાથે ફરતા **3D મૉડલ** | ![વીડિયો](../../docs/capturas/video.png) માઉસ ફેરવીને આગળ-પાછળ થતો **વીડિયો** |
| ![સરખામણી](../../docs/capturas/comparar.png) બે ફોલ્ડરની સરખામણી કરતું **ડ્યુઅલ પેન** | ![સિંક](../../docs/capturas/sincronizar.png) એક પગલામાં **સિંક** |
| ![ડુપ્લિકેટ](../../docs/capturas/duplicados.png) નામ, સાઇઝ અને કન્ટેન્ટ પ્રમાણે **ડુપ્લિકેટ** | ![ડિસ્ક નકશો](../../docs/capturas/mapa.png) **ડિસ્ક વપરાશનો નકશો** |
| ![કમાન્ડ પૅલેટ](../../docs/capturas/paleta.png) **કમાન્ડ પૅલેટ** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![શૉર્ટકટ](../../docs/capturas/atajos.png) **બદલી શકાય તેવા શૉર્ટકટ** |

## કેટલું ઝડપી

એક PC (Ryzen, NVMe SSD, NVIDIA GT 1030, Windows 11) પર માપેલું, Windows ના પોતાના એન્જિન સામે.

| કામ | Lince Explorer | Windows નું પોતાનું એન્જિન |
|---|--:|--:|
| 100,000 ફાઇલોવાળું ફોલ્ડર ખોલવું, ઍપ બૅકગ્રાઉન્ડમાં | **112 ms** | |
| 100,000 ફાઇલોવાળું ફોલ્ડર ખોલવું, કોલ્ડ સ્ટાર્ટથી | **179 ms** | |
| 100 ફોલ્ડરમાં 4 KB ની 10,000 ફાઇલો કૉપી કરવી | **2.4 s** | 30 s |
| 100 ફોલ્ડરની 20,000 ફાઇલો રિસાયકલ બિનમાં મોકલવી | **9–13 ms** | 3.2 s |
| 23 લાખ એન્ટ્રીવાળી ડ્રાઇવમાં નામથી શોધ | **24 ms** | |
| 100,000 ફાઇલોવાળું ફોલ્ડર ખુલ્લું હોય ત્યારે મેમરી | **33 MB** | |
| બૅકગ્રાઉન્ડમાં છુપાયેલું હોય ત્યારે મેમરી | **5–18 MB** | |

<details>
<summary><b>દરેક માપ, અને તે કેવી રીતે લેવાયું</b></summary>

#### ફોલ્ડર ખોલવું

ઍપ શરૂ થાય ત્યારથી ફોલ્ડરની લિસ્ટ સ્થિર થાય ત્યાં સુધીનો સમય: વિન્ડોને દર 25 ms એ
`PrintWindow` થી કૅપ્ચર કરવામાં આવે છે અને "તૈયાર" એટલે 500 ms સુધી કોઈ ફેરફાર ન થાય તે પહેલાંનો છેલ્લો ફેરફાર. વૉર્મ-અપ પછી ત્રણ રનનો મીડિયન.
વિન્ડો / તૈયાર / મેમરી (Task Manager નો આંકડો). કોલ્ડ સ્ટાર્ટ દરમિયાન ડ્રાઇવ ઇન્ડેક્સ લોડ થતો નથી.

| કોલ્ડ સ્ટાર્ટથી | Lince Explorer |
|---|---|
| ખાલી ફોલ્ડર | 124 ms / **151 ms** / **21 MB** |
| 1,000 ફાઇલો | 120 ms / **154 ms** / **26 MB** |
| 10,000 ફાઇલો | 123 ms / **162 ms** / **26 MB** |
| 100,000 ફાઇલો | 123 ms / **179 ms** / **33 MB** |

| ઍપ પહેલેથી બૅકગ્રાઉન્ડમાં ચાલુ હોય | Lince Explorer |
|---|---|
| ખાલી ફોલ્ડર | 90 ms / **103 ms** / **5 MB** |
| 1,000 ફાઇલો | 94 ms / **107 ms** / **7 MB** |
| 10,000 ફાઇલો | 90 ms / **105 ms** / **8 MB** |
| 100,000 ફાઇલો | 98 ms / **112 ms** / **18 MB** |

#### કૉપી કરવું અને ડિલીટ કરવું

- 100 ફોલ્ડરમાં 4 KB ની 10,000 ફાઇલો, વારાફરતી 8 રાઉન્ડ, મીડિયન: Lince Explorer 2.42 s, Windows નું કૉપી એન્જિન
  (જે File Explorer વાપરે છે) 29–31 s. નાની ફાઇલો SSD પર એકસાથે 16, ફરતી ડિસ્ક પર એક-એક કરીને અને નેટવર્ક ડ્રાઇવ પર એકસાથે 4 કૉપી થાય છે.
- 100 ફોલ્ડરની 20,000 ફાઇલો રિસાયકલ બિનમાં: 9–13 ms, Windows નું એન્જિન 3.2 s. ફાઇલો ડ્રાઇવના
  `$Recycle.Bin` માં એ જ ફૉર્મેટમાં ખસેડાય છે જે Windows વાપરે છે, તેથી ડેસ્કટૉપનું રિસાયકલ બિન તેમને જુએ છે અને પાછી લાવી શકે છે.

#### શોધ

- ઇન્ડેક્સ સાથે આખી D: ડ્રાઇવ (22.9 લાખ એન્ટ્રી) માં નામથી: 24 ms. C: ના એક ફોલ્ડરની અંદર: 8 ms.
- આખા PC પર `fecha:hoy` (આજે), ત્રણ ડ્રાઇવના NTFS ચેન્જ જર્નલમાંથી: 2 s માં 4,494 પરિણામ.
- સીધું NTFS Master File Table માંથી ઇન્ડેક્સ બનાવવો: USB હાર્ડ ડિસ્ક પર 15.7 લાખ એન્ટ્રી 137 s માં.

#### તે આટલું ઝડપી કેમ છે

- પોતાની Direct3D 11 વિન્ડો: પહેલી ફ્રેમ WARP (Windows નું CPU રેન્ડરર, ~10 ms) દોરે છે, જ્યારે ગ્રાફિક્સ કાર્ડ
  બીજા થ્રેડમાં શરૂ થાય છે, અને એક સેકન્ડ પછી સ્ક્રીન પર કંઈ બદલાયા વિના કાર્ડ કામ સંભાળી લે છે.
- આઇકન અને ફાઇલ પ્રકારો ડિસ્ક પર કૅશ થાય છે, તેથી પહેલી ફ્રેમ પહેલેથી જ પૂરી હોય છે.
- ફોલ્ડર `GetFileInformationByHandleEx` થી લિસ્ટ થાય છે (~28 ms માં 100,000 ફાઇલો), અને વિન્ડોના થ્રેડ પર ક્યારેય ડિસ્કનું કોઈ કામ ચાલતું નથી.
- બૅકગ્રાઉન્ડમાં, તમે જે ફોલ્ડર ખોલો તે વિન્ડો છુપાયેલી હોય ત્યારે જ લિસ્ટ થઈ જાય છે અને પહેલેથી દોરાયેલું દેખાય છે.

</details>

## તે શું કરે છે

- **બ્રાઉઝિંગ.** પિન, રિનેમ અને આગળ-પાછળ ગોઠવી શકાય તેવા ટૅબ, માઉસના સાઇડ બટનથી પાછળ અને આગળ, ડ્યુઅલ પેન, આઇકન, લિસ્ટ, કૉલમ
  અને ગૅલરી, પ્રિવ્યૂ પેન, રંગીન ટૅગ, "આ PC", રિસાયકલ બિન અને નેટવર્ક શેર.
- **શોધ.** તમારી ડ્રાઇવનો નામ-ઇન્ડેક્સ (Everything ની જેમ), જે NTFS જર્નલથી અપડેટ રહે છે, પ્રકાર, સાઇઝ,
  તારીખ, પાથ, કન્ટેન્ટ અને રેગ્યુલર એક્સપ્રેશન માટે ફિલ્ટર, અને સાઇડબારમાં સેવ કરેલી શોધ.
- **ફાઇલો.** અનડુ અને રીડુ, પ્રિવ્યૂ સાથે બલ્ક રિનેમ, જરૂર પડે ત્યારે ફોલ્ડર સાઇઝ, Windows નું આખું કૉન્ટેક્સ્ટ મેનૂ, બીજી દરેક ઍપ સાથે
  ડ્રૅગ એન્ડ ડ્રૉપ, અને પૉઝ તથા કૉન્ફ્લિક્ટ સંભાળતી કૉપી કતાર.
- **આર્કાઇવ.** ZIP, 7z, RAR, tar અને ISO ફોલ્ડરની જેમ ખૂલે છે; ZIP, 7z અને tar અંદરથી જ એડિટ કરી શકાય છે.
- **ટૂલ.** બે ફોલ્ડરની સરખામણી અને સિંક, ડુપ્લિકેટ શોધવા, ડિસ્ક વપરાશનો નકશો, અને Wi-Fi પર ફોન પર અને ફોનમાંથી ફાઇલો મોકલવી.
- **Windows.** વૈકલ્પિક રીતે કૉન્ટેક્સ્ટ મેનૂમાં "Lince માં ખોલો", <kbd>Win</kbd>+<kbd>E</kbd>, અને દરેક ફોલ્ડર Lince
  Explorer થી ખોલવું. તે ફક્ત `HKEY_CURRENT_USER` ને સ્પર્શે છે અને સેટિંગ્સમાંથી પાછું વાળી શકાય છે.
- **બૅકગ્રાઉન્ડ.** વિન્ડો બંધ કરવાથી તે ખૂબ ઓછી મેમરી સાથે છુપાયેલું રહે છે, તેથી લગભગ તરત ફરી ખૂલે છે.

<details>
<summary><b>કીબોર્ડ</b></summary>

દરેક શૉર્ટકટ સેટિંગ્સ › શૉર્ટકટમાં બદલી શકાય છે.

| કી | તે શું કરે છે |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> અથવા <kbd>F1</kbd> | કમાન્ડ પૅલેટ (કોઈ પણ ઍપમાંથી <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | શોધ / અદ્યતન શોધ |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | કોઈ ફોલ્ડર પર જાઓ |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | નવું ટૅબ / ટૅબ બંધ કરો |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | આઇકન, લિસ્ટ, કૉલમ, ગૅલરી |
| <kbd>Space</kbd> | ક્વિક લુક |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | ડ્યુઅલ પેન / બાજુ બદલો |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | બંને બાજુની સરખામણી / સિંક |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | બીજી બાજુ કૉપી / મૂવ |
| <kbd>F2</kbd> | રિનેમ (ઘણી પસંદ કરી હોય તો: બલ્ક રિનેમ) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | રિસાયકલ બિન / કાયમ માટે ડિલીટ |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | અનડુ / રીડુ |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | ફોલ્ડર સાઇઝ / ડિસ્ક વપરાશનો નકશો |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | છુપાયેલી આઇટમ બતાવો |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | સેટિંગ્સ |

</details>

## ઇન્સ્ટોલ

**ઇન્સ્ટોલર:** [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (અથવા ARM પર Windows માટે
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe)) ડાઉનલોડ કરો અને ચલાવો. તે ફક્ત તમારા યુઝર માટે ઇન્સ્ટોલ થાય છે, તેથી ઍડમિનિસ્ટ્રેટર
અધિકારો માંગતું નથી (ઇચ્છો તો તેના બદલે "બધા યુઝર" પસંદ કરી શકો છો), Lince Explorer ને Start મેનૂમાં ઉમેરે છે અને Windows ઇન્ટિગ્રેશન
પસંદ કરવા દે છે: રાઇટ-ક્લિક મેનૂમાં "Open in Lince", Win+E અને ફોલ્ડરને ડિફૉલ્ટ રીતે ખોલવા.
તેને બીજી કોઈ પણ ઍપની જેમ **સેટિંગ્સ → ઍપ્સ** માંથી દૂર કરો.

**પોર્ટેબલ:** [પોર્ટેબલ zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)) ડાઉનલોડ કરો, તેને ક્યાંય પણ અનઝિપ કરો અને `lince.exe` ખોલો.

તેને Windows 10 કે 11 જોઈએ. સેટિંગ્સ `%APPDATA%\Lince` માં અને શોધ ઇન્ડેક્સ તથા કૅશ `%LOCALAPPDATA%\Lince` માં રહે છે.

Lince Explorer ફક્ત Windows માટે છે: તે Direct3D 11, Windows શેલ, NTFS જર્નલ અને Master File Table, Media Foundation
અને રિસાયકલ બિન પર બનેલું છે.

<a id="build-from-source"></a>

### સોર્સમાંથી બિલ્ડ કરો

તમારે [Rust](https://rustup.rs) 1.100 કે તેથી નવું અને Visual Studio ના C++ બિલ્ડ ટૂલ (Rust નું MSVC ટૂલચેન લિંકિંગ માટે તેનો ઉપયોગ કરે છે) જોઈશે.

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

ઇન્સ્ટોલર બિલ્ડ કરવા માટે [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 કે તેથી નવું ઇન્સ્ટોલ કરો અને આ ચલાવો:
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (આઉટપુટ `dist\` માં જાય છે).

`v0.2.0` જેવો ટૅગ push કરવાથી [GitHub Actions](../../.github/workflows/release.yml) ટેસ્ટ ચલાવે છે, x64 અને ARM64 બિલ્ડ કરે છે અને
ઇન્સ્ટોલર તથા પોર્ટેબલ zip ફાઇલો રિલીઝમાં જોડે છે.

<details>
<summary><b>પ્રોજેક્ટની રચના</b></summary>

| ફોલ્ડર | તેમાં શું છે |
|---|---|
| `src/gfx` | વિન્ડો: winit, egui-winit અને એક Direct3D 11 રેન્ડરર |
| `src/app` | તમે જે કંઈ જુઓ છો તે બધું: ટૅબ, વ્યૂ, પ્રિવ્યૂ, પૅલેટ, સેટિંગ્સ, ડ્યુઅલ પેન, સિંક, ડુપ્લિકેટ |
| `src/search` | ડ્રાઇવ ઇન્ડેક્સ, NTFS જર્નલ અને ડિસ્ક પર ફરીને શોધ |
| `src/archive` | ZIP, 7z, RAR, tar અને ISO: લિસ્ટિંગ, વાંચન, એક્સ્ટ્રૅક્ટ, એડિટ |
| `src/win` | Windows સાથે વાત કરતું બધું: લિસ્ટિંગ, આઇકન, શેલ મેનૂ, રિસાયકલ બિન, વીડિયો, PDF, ફૉન્ટ, 3D |
| `src/core` | ટેસ્ટ સાથેનું શુદ્ધ લૉજિક: નેચરલ સૉર્ટ, ક્વેરી, ફૉર્મેટ, લાઇન ડિફ |
| `vendor/egui-winit` | egui-winit, એક લાઇનના ફિક્સ સાથે જેથી AltGr થી ટેક્સ્ટ ટાઇપ થાય |

વધુ વિગતો (સ્પેનિશમાં): [ફીચર](../../docs/FUNCIONES.md), [આર્કિટેક્ચર](../../docs/ARQUITECTURA.md), [પર્ફોર્મન્સ](../../docs/RENDIMIENTO.md).

</details>

## યોગદાન

બગ રિપોર્ટ, વિચારો અને pull request નું સ્વાગત છે: [CONTRIBUTING.md](../../CONTRIBUTING.md) જુઓ. સુરક્ષા સંબંધિત સમસ્યાઓ કૃપા કરીને ખાનગી રીતે
રિપોર્ટ કરો, જેમ [SECURITY.md](../../SECURITY.md) માં સમજાવ્યું છે.

## આભાર

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  અને `Cargo.toml` માંના બાકીના crates.
- RAR આર્કાઇવ [rarchive](https://crates.io/crates/rarchive) (MIT) વડે વંચાય છે, જે Rust માં લખાયેલું RAR રીડર છે.
- ફાઇલ-પ્રકારના આઇકન [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT) માંથી છે.

## લાઇસન્સ

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Lince Explorer નું નામ, લોગો અને આઇકન `docs/marca/` અને `assets/` માં છે.
