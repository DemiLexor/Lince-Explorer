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

## 0.1.12 માં નવું શું છે

- **ઑર્ગનાઇઝ**: કમાન્ડ બારનું એક બટન ફોલ્ડરની છૂટીછવાઈ ફાઇલોને પ્રકાર પ્રમાણે સબફોલ્ડરમાં ગોઠવી દે છે (pdf, html, jpg… અથવા ઇમેજ, ડૉક્યુમેન્ટ, કોડ…).
- **શેલ્ફ**: ઘણા ફોલ્ડરમાંથી ફાઇલો ભેગી કરો અને બધી એકસાથે બીજા ફોલ્ડરમાં મૂકો.
- **ઑટોમેટિક નિયમો**: "Downloads માં જે કંઈ આવે, જો તે PDF હોય, તો Documents\PDF માં જાય".
- ફાઇલનાં **પાછલાં વર્ઝન**, Windows પહેલેથી રાખે છે તે કૉપીમાંથી.
- **એન્ક્રિપ્ટેડ વૉલ્ટ**: પાસવર્ડથી સુરક્ષિત ફોલ્ડર જે બીજા કોઈ પણ ફોલ્ડરની જેમ ખૂલે છે.
- Windows 11 નાં નવાં બિલ્ડ પર <kbd>Win</kbd>+<kbd>E</kbd> ફરીથી Lince ખોલે છે.

આખી યાદી [CHANGELOG.md](../../CHANGELOG.md) માં છે.

## સુવિધાઓ

### Windows 11 જેવો દેખાવ અને અનુભવ

ટૅબ એકદમ ઉપર હોય છે, ટૂલબાર આખી વિન્ડોમાં ફેલાયેલો હોય છે અને સાઇડબારમાં તમારાં મનપસંદ, ડ્રાઇવ (તે કેટલી ભરાઈ છે તે બતાવતા બાર સાથે), નેટવર્ક અને રંગીન ટૅગ હોય છે. લાઇટ મોડ, ડાર્ક મોડ કે Windows જે વાપરે તે.

**ઍડ્રેસ બાર.** ફોલ્ડરના નામ પર ક્લિક કરો (અથવા <kbd>Ctrl</kbd>+<kbd>L</kbd> દબાવો) અને પાથ ટાઇપ કરો. તમારા તાજેતરના ફોલ્ડર નીચે ખૂલે છે, અને ટાઇપ કરતાં તે મેળ ખાતા સબફોલ્ડર સૂચવે છે: પસંદ કરવા <kbd>↑</kbd>/<kbd>↓</kbd>, પૂરું કરવા <kbd>Tab</kbd>, જવા માટે <kbd>Enter</kbd>. તે `%VARIABLES%`, નેટવર્ક પાથ અને `cmd` કે `code .` જેવા કમાન્ડ પણ સ્વીકારે છે.

![તાજેતરના ફોલ્ડર અને સૂચનો સાથે ઍડ્રેસ બાર](../capturas/barra-direcciones.png)

**કમાન્ડ બાર.** નવું ફોલ્ડર કે ટેક્સ્ટ ડૉક્યુમેન્ટ, કટ, કૉપી, પેસ્ટ, રિનેમ, શેર અને ડિલીટ, સાથે **સૉર્ટ** અને **વ્યૂ** મેનૂ. તમે જે પસંદ કરો તે પોતાની ક્રિયાઓ ઉમેરે છે, Windows ની જેમ: ફોટા માટે *ડેસ્કટૉપ બૅકગ્રાઉન્ડ તરીકે સેટ કરો* અને *ડાબે/જમણે ફેરવો*, આર્કાઇવ માટે *બધું એક્સટ્રૅક્ટ કરો*.

![સૉર્ટ મેનૂ સાથે કમાન્ડ બાર](../capturas/barra-comandos.png)

### ફોલ્ડર જોવાની ચાર રીત

**લિસ્ટ**, જેના કૉલમ સૉર્ટ અને રીસાઇઝ કરી શકાય છે, અને જમણી બાજુ વિગતો પેન.

![વિગતો પેન સાથે લિસ્ટ વ્યૂ](../capturas/principal.png)

સાચા થંબનેલવાળા **આઇકન**: ફોટા, વીડિયો, PDF, Office ડૉક્યુમેન્ટ અને 3D મૉડલ. દરેક ફાઇલ પોતાનો સામાન્ય આઇકન કે થંબનેલ જાળવે છે, અને ખૂણામાં નાનો બૅજ એક નજરમાં તેનો પ્રકાર કહી દે છે (1,100 થી વધુ એક્સટેન્શન, Material Icon Theme ની શૈલીમાં).

![થંબનેલ અને ફાઇલ પ્રકારના બૅજવાળા આઇકન](../capturas/iconos.png)

**Windows જેવી આઇકન સાઇઝ**: ખૂબ મોટા, મોટા, મધ્યમ અને નાના, વ્યૂ મેનૂમાંથી, અથવા તેમની વચ્ચેની કોઈ પણ સાઇઝ <kbd>Ctrl</kbd> + માઉસ વ્હીલથી કે સ્ટેટસ બારના સ્લાઇડરથી.

![ખૂબ મોટા આઇકન અને વ્યૂ મેનૂ](../capturas/tamanos-iconos.png)

**કૉલમ**, macOS Finder ની જેમ: દરેક ફોલ્ડર આગલા કૉલમમાં ખૂલે છે, અને છેલ્લો કૉલમ ફાઇલનો પ્રિવ્યૂ બતાવે છે.

![JSON પ્રિવ્યૂ સાથે કૉલમ વ્યૂ](../capturas/columnas.png)

**ગૅલરી**: ઉપર મોટો પ્રિવ્યૂ અને નીચે થંબનેલની પટ્ટી, જેથી <kbd>←</kbd> અને <kbd>→</kbd> થી ફોટા જોઈ શકાય.

![ગૅલરી વ્યૂ](../capturas/galeria.png)

### બીજી ઍપ ખોલ્યા વિના લગભગ બધાનો પ્રિવ્યૂ

વિગતો પેન ફાઇલ બતાવે છે, અને <kbd>Space</kbd> તેને મોટી ખોલે છે (ક્વિક લુક, Quick Look). બીજો કોઈ પ્રોગ્રામ ઇન્સ્ટોલ કરવાની જરૂર નથી.

**3D મૉડલ** (glTF/GLB, FBX, 3MF, STL અને OBJ) તેમના પર માઉસ ફેરવતાં ફરે છે. Bambu Studio, PrusaSlicer કે Cura ની 3MF ફાઇલો પોતાની અંદર રાખેલું ચિત્ર બતાવે છે.

![વિગતો પેનમાં 3D મૉડલ](../capturas/modelo-3d.png)

દરેક પેજ સાથે **PDF**, ઉપરાંત Word, Excel અને PowerPoint.

![વિગતો પેનમાં PDF](../capturas/pdf.png)

**વીડિયો અને ઑડિયો** અવાજ સાથે ચાલે છે; આઇકન વ્યૂમાં, વીડિયો પર માઉસ ફેરવવાથી તે આગળ-પાછળ થાય છે, YouTube ની જેમ.

![વિગતો પેનમાં વીડિયો](../capturas/video.png)

**સિન્ટેક્સ રંગોવાળો કોડ** (લગભગ 30 ભાષાઓ) અને ટેક્સ્ટ, પેનમાં કે <kbd>Space</kbd> થી.

![JavaScript ફાઇલ પર ક્વિક લુક](../capturas/vista-rapida-codigo.png)

ઇન્સ્ટોલ કર્યા વિના **ફૉન્ટ**, તેમના નામ અને લેખક સાથે.

![ફૉન્ટનો પ્રિવ્યૂ](../capturas/fuente.png)

### આર્કાઇવ ફોલ્ડરની જેમ ખૂલે છે

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) અને ISO ડબલ ક્લિકથી ખૂલે છે અને તમે તેમને કોઈ પણ ફોલ્ડરની જેમ બ્રાઉઝ કરો છો, અંદર થંબનેલ અને પ્રિવ્યૂ સાથે. ZIP, 7z અને tar અંદરથી બદલી શકાય છે: પેસ્ટ, રિનેમ, ડિલીટ કે ફોલ્ડર ઉમેરવું. પાસવર્ડવાળા આર્કાઇવ તે એક જ વાર પૂછે છે.

![ZIP ની અંદર, થંબનેલ સાથે](../capturas/zip.png)

RAR ને Rust માં લખાયેલો રીડર વાંચે છે; WinRAR ની જરૂર નથી.

![RAR ની અંદર, કોડ પ્રિવ્યૂ સાથે](../capturas/rar.png)

વૈકલ્પિક AES-256 પાસવર્ડ સાથે ZIP કે 7z માં **કમ્પ્રેસ કરો**.

![ત્રણ ફોટા કમ્પ્રેસ કરવા](../capturas/comprimir.png)

### શોધ

આખી ડ્રાઇવમાં **તરત શોધ**: Lince ફાઇલ નામોનો પોતાનો ઇન્ડેક્સ રાખે છે (Everything ની જેમ) અને તેને NTFS ચેન્જ જર્નલથી અપડેટ કરે છે. આ ફોલ્ડરમાં, તેના સબફોલ્ડરમાં કે બધે શોધો.

![શોધનાં પરિણામો](../capturas/buscar.png)

શોધ બૉક્સના ફિલ્ટર બટનથી (અથવા <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>) **અદ્યતન શોધ**: પ્રકાર, સાઇઝ, તારીખ, પાથ, ફાઇલોની અંદરનું ટેક્સ્ટ અને રેગ્યુલર એક્સપ્રેશન, ક્લિક કરવાની ચિપ તરીકે કે ટાઇપ કરેલા શબ્દો તરીકે (`tipo:imagen tamaño:>60kb`). શોધ સેવ કરો અને તે સાઇડબારમાં રહે છે.

![ફિલ્ટર સાથે અદ્યતન શોધ](../capturas/busqueda-avanzada.png)

### ટૂલ

**ટૂલ** મેનૂમાં (રેન્ચ) બધું એક ક્લિક દૂર છે, દરેક સાથે એક લીટી જે કહે છે કે તે શું કરે છે.

![ટૂલ મેનૂ](../capturas/herramientas.png)

**ડ્યુઅલ પેન અને સરખામણી.** બે ફોલ્ડર બાજુ-બાજુમાં (<kbd>Ctrl</kbd>+<kbd>D</kbd>), તેમની વચ્ચે કૉપી કે મૂવ કરવા માટે. *સરખામણી* એ ચિહ્નિત કરે છે જે ફક્ત એક બાજુ છે કે અલગ છે.

![બે ફોલ્ડરની સરખામણી](../capturas/comparar.png)

એક જ પગલામાં **સિંક**: ડાબેથી જમણે, જમણેથી ડાબે, બંને તરફ કે મિરર. કરતાં પહેલાં બતાવે છે કે શું કૉપી થશે.

![બે ફોલ્ડર સિંક કરવા](../capturas/sincronizar.png)

**ડુપ્લિકેટ શોધક**: સમાન નામ, સાઇઝ અને કન્ટેન્ટવાળી ફાઇલો, તમને પાછી મળનારી જગ્યા પ્રમાણે ગ્રુપ કરેલી. સૌથી જૂની કે સૌથી નવી કૉપી રાખો અને બાકીની રિસાયકલ બિનમાં મોકલો.

![ડુપ્લિકેટ](../capturas/duplicados.png)

**ડિસ્ક વપરાશનો નકશો**: જેટલી જગ્યા લે તેટલા મોટા લંબચોરસ, પ્રકાર પ્રમાણે રંગેલા, લેજન્ડ સાથે. અંદર જવા ફોલ્ડર પર ક્લિક કરો.

![ડિસ્ક વપરાશનો નકશો](../capturas/mapa.png)

લિસ્ટમાં જરૂર પડે ત્યારે **ફોલ્ડર સાઇઝ** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![લિસ્ટમાં ફોલ્ડર સાઇઝ](../capturas/tamanos-carpetas.png)

**Wi-Fi પર ફોન.** ફોનથી QR કોડ સ્કૅન કરો અને ફોટા તથા વીડિયો PC પર મોકલો, અથવા PC પર ફાઇલો પસંદ કરો જેથી તે ફોન પર ડાઉનલોડ થાય. કંઈ પણ ઇન્ટરનેટમાંથી પસાર થતું નથી અને ફોન પર કોઈ ઍપની જરૂર નથી.

![ફોનમાંથી ફાઇલો મેળવવી](../capturas/telefono.png)

કોઈ પણ ફાઇલ કે ફોલ્ડર માટે **રંગીન ટૅગ**, સાઇડબારમાં યાદીબદ્ધ, જેથી કોઈ ટૅગવાળી બધી ફાઇલો જોઈ શકાય.

![રંગીન ટૅગ](../capturas/etiquetas.png)

**બલ્ક રિનેમ** (ઘણી ફાઇલો પસંદ કરીને <kbd>F2</kbd>): શોધો અને બદલો, આગળ કે પાછળ ઉમેરો, નંબર આપો, દરેક નવા નામના પ્રિવ્યૂ સાથે.

![બલ્ક રિનેમ](../capturas/renombrar.png)

### વ્યવસ્થિત કરો અને સુરક્ષિત રાખો

**ઑર્ગનાઇઝ** (કમાન્ડ બારમાં, સૉર્ટ અને વ્યૂની બાજુમાં): દરેક ફાઇલ પ્રકાર માટે એક ફોલ્ડર બનાવે છે અને છૂટીછવાઈ ફાઇલોને તેમાં ખસેડે છે, એક્સટેન્શન પ્રમાણે (`pdf`, `html`, `jpg`…) અથવા શ્રેણી પ્રમાણે (ઇમેજ, ડૉક્યુમેન્ટ, વીડિયો, કોડ, 3D મૉડલ…). કંઈ પણ ખસે તે પહેલાં તમે દરેક ફોલ્ડર જુઓ છો, હજી ડાઉનલોડ થતી કે ખુલ્લી ફાઇલો પોતાની જગ્યાએ જ રહે છે, અને <kbd>Ctrl</kbd>+<kbd>Z</kbd> બધું પાછું મૂકી દે છે.

![ફાઇલ પ્રકાર પ્રમાણે ફોલ્ડર ઑર્ગનાઇઝ કરવું](../capturas/organizar.png)

**શેલ્ફ** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>, અથવા ફાઇલો તેના પર ડ્રૅગ કરો): જુદાં જુદાં ફોલ્ડરની ફાઇલો માટેની ટ્રે. પછી તે બધી તમે જે ફોલ્ડરમાં છો તેમાં કૉપી કે મૂવ કરો, અથવા બધી એકસાથે કોઈ પણ ઍપમાં ડ્રૅગ કરો.

![ઘણા ફોલ્ડરની ફાઇલો સાથેનું શેલ્ફ](../capturas/estante.png)

**ઑટોમેટિક નિયમો**: "Downloads માં જે કંઈ આવે, જો તે PDF હોય, તો Documents\PDF\\{año} માં જાય". દરેક ફાઇલ ડાઉનલોડ પૂરું થાય ત્યારે ખસેડાય છે, Lince ખુલ્લું હોય કે બૅકગ્રાઉન્ડમાં હોય; કોઈ નિયમ ખસેડવાને બદલે કૉપી પણ કરી શકે છે, નામના કોઈ ભાગ સાથે મેળ ખાઈ શકે છે, અને પહેલેથી રહેલી ફાઇલો પર પણ લાગુ કરી શકાય છે. દરેક ખસેડવાનું અનડૂ કરી શકાય છે.

![ઑટોમેટિક નિયમો](../capturas/reglas.png)

**એન્ક્રિપ્ટેડ વૉલ્ટ** (નવું › એન્ક્રિપ્ટેડ વૉલ્ટ): પાસવર્ડથી સુરક્ષિત ફોલ્ડર જે બીજા કોઈ પણ ફોલ્ડરની જેમ ખૂલે છે, અંદર પ્રિવ્યૂ, ડ્રૅગ એન્ડ ડ્રૉપ અને રિનેમ સાથે. બંધ હોય ત્યારે તેનું કન્ટેન્ટ અને ફાઇલોનાં નામ પણ એન્ક્રિપ્ટેડ હોય છે (AES-256). Lince બૅકગ્રાઉન્ડમાં જાય ત્યારે તે આપમેળે બંધ થઈ જાય છે, અને તેમાંથી ખોલેલી ફાઇલો ટેમ્પરરી ફોલ્ડરમાંથી ભૂંસી નખાય છે. તે એક સામાન્ય 7z ફાઇલ છે, તેથી 7-Zip પણ તેને પાસવર્ડથી ખોલી શકે છે.

![ખુલ્લા વૉલ્ટની અંદર](../capturas/boveda.png)

ફાઇલનાં **પાછલાં વર્ઝન** (રાઇટ-ક્લિક › પાછલાં વર્ઝન): Windows પહેલેથી રાખે છે તે કૉપી, File History અને વૉલ્યૂમ સ્નેપશૉટમાંથી. એક ખોલો, ફાઇલની બાજુમાં સેવ કરો, અથવા રિસ્ટોર કરો (હાલની ફાઇલ રિસાયકલ બિનમાં જાય છે). જો Windows કૉપી રાખતું ન હોય, તો File History કેવી રીતે ચાલુ કરવું તે સમજાવે છે.

![ફાઇલનાં પાછલાં વર્ઝન](../capturas/versiones.png)

### દરેક કમાન્ડ અને શૉર્ટકટ

**કમાન્ડ પૅલેટ** (<kbd>Ctrl</kbd>+<kbd>P</kbd>, અથવા કોઈ પણ ઍપમાંથી <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>): તમારે જે કરવું હોય તે ટાઇપ કરો.

![કમાન્ડ પૅલેટ](../capturas/paleta.png)

**સેટિંગ્સ**: દેખાવ, વિન્ડો બટન જમણે કે ડાબે, ફાઇલ આઇકન, ડિફૉલ્ટ વ્યૂ, શોધ, ફોન અને Windows ઇન્ટિગ્રેશન.

![સેટિંગ્સ](../capturas/ajustes.png)

**દરેક કીબોર્ડ શૉર્ટકટ બદલી શકાય છે**, અને એક કમાન્ડના ઘણા શૉર્ટકટ હોઈ શકે છે.

![કીબોર્ડ શૉર્ટકટ](../capturas/atajos.png)

### ડાર્ક મોડ

![ડાર્ક મોડ](../capturas/oscuro.png)

### અને બીજું પણ

- કૉપી, મૂવ, રિનેમ, ડિલીટ, નવા ફોલ્ડર અને આર્કાઇવ માટે **અનડુ અને રીડુ** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>).
- પૉઝ, સ્પીડ અને કૉન્ફ્લિક્ટ સંભાળતી **કૉપી કતાર**.
- પિન, રિનેમ અને આગળ-પાછળ ગોઠવી શકાય તેવા **ટૅબ**, અને માઉસના સાઇડ બટનથી પાછળ અને આગળ.
- **નેટવર્ક**: તમારા નેટવર્કનાં કમ્પ્યુટર અને શેર કરેલા ફોલ્ડર, અથવા `\\server` સાથે કનેક્ટ કરો (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Windows નું આખું કૉન્ટેક્સ્ટ મેનૂ** (7-Zip, Git, ઍન્ટિવાયરસ, "Send to"…) અને બીજી દરેક ઍપ સાથે ડ્રૅગ એન્ડ ડ્રૉપ.
- **Windows ઇન્ટિગ્રેશન** (વૈકલ્પિક): કૉન્ટેક્સ્ટ મેનૂમાં "Lince માં ખોલો", <kbd>Win</kbd>+<kbd>E</kbd>, અને દરેક ફોલ્ડર Lince Explorer થી ખોલવું. તે ફક્ત `HKEY_CURRENT_USER` ને સ્પર્શે છે અને સેટિંગ્સમાંથી પાછું વાળી શકાય છે.
- **હંમેશાં તૈયાર**: વિન્ડો બંધ કરવાથી તે ખૂબ ઓછી મેમરી સાથે છુપાયેલું રહે છે, તેથી લગભગ તરત ફરી ખૂલે છે.
- **સ્ક્રીન રીડર** (Narrator, NVDA) ઇન્ટરફેસ વાંચી શકે છે.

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

## કીબોર્ડ

<details>
<summary><b>બધા શૉર્ટકટ બતાવો</b></summary>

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
