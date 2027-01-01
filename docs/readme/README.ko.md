<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>한국어</b> ·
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
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: Rust로 작성된 Windows용 오픈 소스 파일 탐색기" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>디스크를 기다리지 않는 Windows용 파일 탐색기.</b><br>
  즉각적인 검색, 탭, 듀얼 패널, 폴더처럼 열리는 압축 파일, 그리고 <kbd>Space</kbd>로 보는 미리 보기.<br>
  macOS의 Finder 같은 모습. Rust로 처음부터 작성. 오픈 소스.
</p>

<p align="center"><sub>개발: <b>CloudBird Technologies</b> · 만든 사람: <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.11 s</h3>파일 100,000개가 든 폴더 열기<br><sub>콜드 스타트 시 0.18 s</sub></td>
    <td align="center" width="25%"><h3>12×</h3>작은 파일 10,000개 복사 속도 향상<br><sub>2.4 s, Windows 기본 엔진: 30 s</sub></td>
    <td align="center" width="25%"><h3>0.01 s</h3>파일 20,000개를 휴지통으로 보내기<br><sub>Windows 기본 엔진: 3.2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>파일 230만 개를 이름으로 검색<br><sub>드라이브 자체 인덱스 사용</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="최신 버전" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="다운로드 수" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 및 11, x64 및 ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Rust로 작성" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="MIT 라이선스" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Windows용 다운로드 (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Windows on ARM용 다운로드 (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="소스에서 빌드" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>관리자 권한 없이 쓸 수 있는 Windows 10 및 11용 설치 프로그램입니다. 설치하고 싶지 않다면 <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">포터블 zip</a>을 받으세요.</sub>
</p>

> [!NOTE]
> **현재 인터페이스는 스페인어로만 제공됩니다.** 앱 자체의 번역은 계획되어 있으며, 이 페이지는 23개 언어로 제공됩니다.
> 앱에 아직 코드 서명이 되어 있지 않아 처음 실행할 때 Windows SmartScreen이 "Windows의 PC 보호"라고 표시할 수 있습니다:
> **추가 정보**를 클릭한 다음 **실행**을 클릭하세요.

## 0.1.13의 새로운 기능

- **Lince Mini**: 어느 앱에서든 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>를 누르고 파일을 찾아 Premiere, Blender 또는 코드 편집기로 바로 끌어다 놓으세요.
- **선택한 항목에 맞는 작업**: 이미지(변환, 크기 조정, 압축, 메타데이터, 비교), 압축 파일(내용 보기, 여기에 풀기, 검사), 코드 프로젝트(터미널, 편집기, Git 상태와 변경 내용).
- **폴더 개성**: 폴더마다 고유한 색, 배지, 아이콘, 배경을 지정하세요.

전체 목록은 [CHANGELOG.md](../../CHANGELOG.md)에 있습니다.

## 기능

### Windows 11과 같은 모습과 사용감

탭은 맨 위에 있고, 도구 모음은 창 전체에 걸쳐 있으며, 사이드바에는 즐겨찾기, 드라이브(얼마나 찼는지 보여 주는 막대 포함), 네트워크, 색상 태그가 모여 있습니다. 라이트 모드, 다크 모드 또는 Windows 설정을 따를 수 있습니다.

**주소 표시줄.** 폴더 이름을 클릭하거나 <kbd>Ctrl</kbd>+<kbd>L</kbd>을 누르고 경로를 입력합니다. 최근 폴더가 목록으로 펼쳐지고, 입력하는 동안 일치하는 하위 폴더를 추천합니다. <kbd>↑</kbd>/<kbd>↓</kbd>로 고르고, <kbd>Tab</kbd>으로 완성하고, <kbd>Enter</kbd>로 이동합니다. `%VARIABLES%`, 네트워크 경로, `cmd`나 `code .` 같은 명령도 입력할 수 있습니다.

![최근 폴더와 추천이 표시된 주소 표시줄](../capturas/barra-direcciones.png)

**명령 모음.** 새 폴더나 텍스트 문서 만들기, 잘라내기, 복사, 붙여넣기, 이름 바꾸기, 공유, 삭제와 함께 **정렬** 및 **보기** 메뉴가 있습니다. Windows처럼 선택한 항목에 따라 전용 작업이 추가됩니다. 사진에는 *바탕 화면 배경으로 설정*과 *왼쪽/오른쪽으로 회전*, 압축 파일에는 *모두 압축 풀기*가 나타납니다.

![정렬 메뉴가 열린 명령 모음](../capturas/barra-comandos.png)

### 폴더를 보는 네 가지 방법

**목록**: 정렬하고 너비를 조절할 수 있는 열과 오른쪽의 세부 정보 창.

![세부 정보 창이 있는 목록 보기](../capturas/principal.png)

**아이콘**: 사진, 동영상, PDF, Office 문서, 3D 모델의 실제 썸네일. 모든 파일은 평소의 아이콘이나 썸네일을 그대로 유지하고, 모서리의 작은 배지로 형식을 한눈에 알 수 있습니다(1,100개 이상의 확장자, Material Icon Theme 스타일).

![썸네일과 파일 형식 배지가 있는 아이콘](../capturas/iconos.png)

**Windows와 같은 아이콘 크기**: 보기 메뉴에서 아주 큰, 큰, 보통, 작은 아이콘을 고르거나, <kbd>Ctrl</kbd> + 마우스 휠 또는 상태 표시줄의 슬라이더로 그 사이의 어떤 크기로든 조절할 수 있습니다.

![아주 큰 아이콘과 보기 메뉴](../capturas/tamanos-iconos.png)

**열**: macOS Finder처럼 각 폴더가 다음 열에 열리고, 마지막 열에서 파일을 미리 봅니다.

![JSON 미리 보기가 있는 열 보기](../capturas/columnas.png)

**갤러리**: 위에는 큰 미리 보기, 아래에는 썸네일 줄이 있어 <kbd>←</kbd>와 <kbd>→</kbd>로 사진을 넘겨 볼 수 있습니다.

![갤러리 보기](../capturas/galeria.png)

### 다른 앱을 열지 않고 거의 모든 것을 미리 보기

세부 정보 창에 파일이 표시되고, <kbd>Space</kbd>를 누르면 크게 열립니다(Quick Look). 다른 프로그램을 설치할 필요가 없습니다.

**3D 모델**(glTF/GLB, FBX, 3MF, STL, OBJ)은 마우스를 움직이면 회전합니다. Bambu Studio, PrusaSlicer, Cura에서 만든 3MF 파일은 파일에 담긴 그림을 보여 줍니다.

![세부 정보 창의 3D 모델](../capturas/modelo-3d.png)

**PDF**는 모든 페이지를 보여 주며, Word, Excel, PowerPoint도 지원합니다.

![세부 정보 창의 PDF](../capturas/pdf.png)

**동영상과 오디오**는 소리와 함께 재생됩니다. 아이콘 보기에서는 동영상 위로 마우스를 움직이면 YouTube처럼 장면을 훑어볼 수 있습니다.

![세부 정보 창의 동영상](../capturas/video.png)

**구문 강조가 적용된 코드**(약 30개 언어)와 텍스트를 창에서 또는 <kbd>Space</kbd>로 볼 수 있습니다.

![JavaScript 파일의 빠른 보기](../capturas/vista-rapida-codigo.png)

**글꼴**은 설치하지 않고도 이름, 제작자와 함께 볼 수 있습니다.

![글꼴 미리 보기](../capturas/fuente.png)

### 폴더처럼 열리는 압축 파일

ZIP, RAR, 7z, tar(.tar.gz, .tar.xz, .tar.bz2), ISO는 두 번 클릭하면 열리고 일반 폴더처럼 탐색할 수 있으며, 안에서도 썸네일과 미리 보기가 표시됩니다. ZIP, 7z, tar는 내부를 직접 바꿀 수 있습니다: 붙여넣기, 이름 바꾸기, 삭제, 폴더 추가. 암호가 걸린 압축 파일은 암호를 한 번만 묻습니다.

![썸네일이 표시된 ZIP 내부](../capturas/zip.png)

RAR은 Rust로 작성된 리더로 읽으므로 WinRAR가 필요 없습니다.

![코드 미리 보기가 표시된 RAR 내부](../capturas/rar.png)

ZIP 또는 7z로 **압축**하고, 원하면 AES-256 암호를 걸 수 있습니다.

![사진 세 장 압축하기](../capturas/comprimir.png)

### 검색

드라이브 전체에서 **즉각적인 검색**: Lince는 자체 파일 이름 인덱스를 유지하고(Everything처럼) NTFS 변경 저널로 업데이트합니다. 현재 폴더, 그 하위 폴더 또는 모든 위치에서 검색할 수 있습니다.

![검색 결과](../capturas/buscar.png)

**고급 검색**은 검색 상자의 필터 버튼(또는 <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>)으로 엽니다. 형식, 크기, 날짜, 경로, 파일 안의 텍스트, 정규식을 클릭하는 칩으로도, 직접 입력하는 단어(`tipo:imagen tamaño:>60kb`)로도 지정할 수 있습니다. 검색을 저장하면 사이드바에 남습니다.

![필터가 있는 고급 검색](../capturas/busqueda-avanzada.png)

### 도구

모든 도구가 **도구** 메뉴(렌치 아이콘)에서 클릭 한 번이면 열리며, 각각 무엇을 하는지 한 줄 설명이 붙어 있습니다.

![도구 메뉴](../capturas/herramientas.png)

**듀얼 패널과 비교.** 두 폴더를 나란히 놓고(<kbd>Ctrl</kbd>+<kbd>D</kbd>) 그 사이에서 복사하거나 이동합니다. *비교*는 한쪽에만 있거나 서로 다른 항목을 표시합니다.

![두 폴더 비교](../capturas/comparar.png)

**한 번에 동기화**: 왼쪽에서 오른쪽, 오른쪽에서 왼쪽, 양방향 또는 미러. 실행하기 전에 무엇이 복사될지 보여 줍니다.

![두 폴더 동기화](../capturas/sincronizar.png)

**중복 파일 찾기**: 이름, 크기, 내용이 같은 파일을 되찾을 수 있는 공간별로 묶어 보여 줍니다. 가장 오래된 사본이나 가장 새로운 사본을 남기고 나머지는 휴지통으로 보냅니다.

![중복 파일](../capturas/duplicados.png)

**디스크 사용량 맵**: 차지하는 공간만큼 큰 사각형을 형식별로 색칠하고 범례와 함께 보여 줍니다. 폴더를 클릭하면 안으로 들어갑니다.

![디스크 사용량 맵](../capturas/mapa.png)

**폴더 크기**를 필요할 때 목록에 표시합니다(<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![목록에 표시된 폴더 크기](../capturas/tamanos-carpetas.png)

**Wi-Fi로 휴대폰과 연결.** 휴대폰으로 QR 코드를 스캔해 사진과 동영상을 PC로 보내거나, PC에서 파일을 골라 휴대폰으로 내려받을 수 있습니다. 인터넷을 거치지 않으며 휴대폰에 앱을 설치할 필요도 없습니다.

![휴대폰에서 파일 받기](../capturas/telefono.png)

**색상 태그**는 어떤 파일이나 폴더에도 붙일 수 있으며, 사이드바에 나열되어 태그가 붙은 모든 파일을 볼 수 있습니다.

![색상 태그](../capturas/etiquetas.png)

**일괄 이름 바꾸기**(여러 파일을 선택하고 <kbd>F2</kbd>): 찾아 바꾸기, 앞이나 뒤에 추가, 번호 매기기를 하며 새 이름을 모두 미리 볼 수 있습니다.

![일괄 이름 바꾸기](../capturas/renombrar.png)

### 정리와 보호

**정리**(명령 모음의 정렬 및 보기 옆): 파일 형식마다 폴더를 하나씩 만들고 흩어진 파일을 그 안으로 옮깁니다. 확장자별(`pdf`, `html`, `jpg`…) 또는 종류별(이미지, 문서, 동영상, 코드, 3D 모델…)로 나눌 수 있습니다. 무엇이든 옮기기 전에 모든 폴더를 확인할 수 있고, 아직 다운로드 중이거나 열려 있는 파일은 그대로 두며, <kbd>Ctrl</kbd>+<kbd>Z</kbd>로 모두 되돌릴 수 있습니다.

![파일 형식별로 폴더 정리](../capturas/organizar.png)

**선반**(<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd> 또는 파일을 끌어다 놓기): 여러 폴더의 파일을 담아 두는 트레이입니다. 그런 다음 지금 있는 폴더로 모두 복사하거나 이동할 수 있고, 한꺼번에 아무 앱으로나 끌어다 놓을 수도 있습니다.

![여러 폴더의 파일이 담긴 선반](../capturas/estante.png)

**자동 규칙**: "다운로드에 들어온 파일이 PDF라면 문서\PDF\\{año}로". 각 파일은 다운로드가 끝나면 옮겨지며, Lince가 열려 있을 때든 백그라운드에 있을 때든 마찬가지입니다. 규칙은 옮기는 대신 복사할 수도 있고, 이름의 일부로 일치시키거나 이미 있는 파일에 적용할 수도 있습니다. 모든 이동은 되돌릴 수 있습니다.

![자동 규칙](../capturas/reglas.png)

**암호화된 금고**(새로 만들기 › 암호화된 금고): 암호로 보호되는 폴더로, 다른 폴더처럼 열리고 안에서도 미리 보기, 끌어서 놓기, 이름 바꾸기를 쓸 수 있습니다. 닫혀 있을 때는 내용은 물론 파일 이름까지 암호화됩니다(AES-256). Lince가 백그라운드로 가면 저절로 닫히고, 금고에서 연 파일은 임시 폴더에서 지워집니다. 표준 7z 파일이므로 암호만 있으면 7-Zip으로도 열 수 있습니다.

![열린 금고의 내부](../capturas/boveda.png)

파일의 **이전 버전**(마우스 오른쪽 클릭 › 이전 버전): Windows가 이미 보관하고 있는 사본을 파일 히스토리와 볼륨 섀도 복사본에서 가져옵니다. 하나를 열거나, 파일 옆에 저장하거나, 복원할 수 있습니다(현재 파일은 휴지통으로 갑니다). Windows가 사본을 보관하고 있지 않으면 파일 히스토리를 켜는 방법을 알려 줍니다.

![파일의 이전 버전](../capturas/versiones.png)

### Lince Mini

동영상을 편집하거나 Blender로 모델링하거나 코드를 작성하는 중에 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>를 누르면 마우스 옆에 작은 Lince 창이 모든 창 위에 나타납니다. 입력해서 파일을 찾고(또는 선반, 최근 폴더, 위치에서 둘러보고) 사용하던 앱으로 바로 끌어다 놓으세요. 창을 전환할 필요도, 탐색기 전체를 열 필요도 없고, 흐름도 끊기지 않습니다. <kbd>Ctrl</kbd>+클릭으로 여러 개를 골라 함께 끌고, <kbd>Enter</kbd>로 열고, <kbd>Ctrl</kbd>+<kbd>Enter</kbd>로 전체 Lince에서 파일을 보여 주며, <kbd>Esc</kbd>를 누르거나 다른 곳을 클릭하면 모든 것이 원래대로 돌아갑니다.

![Lince Mini](../capturas/mini.png)

### 선택한 항목에 맞는 작업

마우스 오른쪽 클릭(또는 명령 모음에 나타나는 버튼)으로 선택한 항목에 맞는 작업이 맨 위에 표시됩니다. 하위 메뉴도, 해당되지 않는 옵션도 없습니다:

- **이미지**: PNG, JPG, WebP, BMP, TIFF 또는 GIF로 변환, 백분율이나 최대 크기로 크기 조정, JPG로 압축, 제목·만든 이·태그·설명·등급 편집, 다시 압축하지 않고 카메라, GPS 등의 메타데이터 제거, 두 장을 나란히 비교. 항상 원본 옆에 새 파일이 만들어지며, <kbd>Ctrl</kbd>+<kbd>Z</kbd>로 지울 수 있습니다.
- **압축 파일**: 내용 보기, 여기에 풀기(불필요한 폴더 없이), 폴더에 풀기, 손상 여부 검사.
- **코드 프로젝트**(Rust, Node.js, Python, .NET, Go, Unity… 또는 모든 Git 저장소): 터미널 열기, VS Code, Cursor, VSCodium 또는 Zed에서 폴더 열기, Git 상태(브랜치, 변경된 파일, 마지막 커밋)와 변경 내용을 색으로 구분해 보기.

![명령 모음의 이미지 작업](../capturas/acciones-imagen.png)

![사진 세 장을 한 번에 크기 조정](../capturas/redimensionar.png)

![압축 파일 작업](../capturas/acciones-zip.png)

![프로젝트의 Git 변경 내용](../capturas/git.png)

### 내 폴더를 내 방식대로

**폴더 사용자 지정**(폴더를 마우스 오른쪽 클릭): 색, 배지(사진, 음악, 코드, Git, Blender, 자물쇠…), 아이콘으로 쓸 나만의 이미지, 폴더를 열었을 때 배경으로 쓸 색이나 그림. Lince가 직접 저장하므로 어떤 드라이브에서든 작동하고, 폴더나 그 `desktop.ini`를 건드리지 않으며, 폴더 이름을 바꿔도 따라갑니다.

![고유한 색과 배지가 있는 폴더](../capturas/identidad.png)

![폴더 사용자 지정](../capturas/personalizar.png)

![고유한 배경이 있는 폴더](../capturas/fondo.png)

### 모든 명령과 단축키

**명령 팔레트**(<kbd>Ctrl</kbd>+<kbd>P</kbd>): 하고 싶은 일을 입력하세요.

![명령 팔레트](../capturas/paleta.png)

**설정**: 모양, 창 버튼 위치(오른쪽 또는 왼쪽), 파일 아이콘, 기본 보기, 검색, 휴대폰, Windows 통합.

![설정](../capturas/ajustes.png)

**모든 키보드 단축키를 변경할 수 있으며**, 하나의 명령에 여러 단축키를 지정할 수 있습니다.

![키보드 단축키](../capturas/atajos.png)

### 다크 모드

![다크 모드](../capturas/oscuro.png)

### 그 밖에

- 복사, 이동, 이름 바꾸기, 삭제, 새 폴더, 압축 파일에 대한 **실행 취소와 다시 실행**(<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>).
- 일시 중지, 속도 표시, 충돌 처리가 가능한 **복사 대기열**.
- 고정, 이름 변경, 순서 변경이 가능한 **탭**과 마우스 측면 버튼으로 뒤로/앞으로 이동.
- **네트워크**: 네트워크의 컴퓨터와 공유 폴더, 또는 `\\server`에 연결(<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Windows 전체 컨텍스트 메뉴**(7-Zip, Git, 백신, "보내기"…)와 다른 모든 앱과의 끌어서 놓기.
- **Windows 통합**(선택 사항): 컨텍스트 메뉴의 "Lince에서 열기", <kbd>Win</kbd>+<kbd>E</kbd>, 모든 폴더를 Lince Explorer로 열기. `HKEY_CURRENT_USER`만 건드리며 설정에서 되돌릴 수 있습니다.
- **항상 준비 완료**: 창을 닫아도 아주 적은 메모리로 숨겨진 채 남아 있어, 다시 열 때 거의 즉시 열립니다.
- **화면 낭독기**(내레이터, NVDA)가 인터페이스를 읽을 수 있습니다.

## 얼마나 빠른가

한 대의 PC(Ryzen, NVMe SSD, NVIDIA GT 1030, Windows 11)에서 Windows 기본 엔진과 비교해 측정했습니다.

| 작업 | Lince Explorer | Windows 기본 엔진 |
|---|--:|--:|
| 파일 100,000개 폴더 열기, 앱이 백그라운드에서 실행 중 | **112 ms** | |
| 파일 100,000개 폴더 열기, 콜드 스타트 | **179 ms** | |
| 폴더 100개에 담긴 4 KB 파일 10,000개 복사 | **2.4 s** | 30 s |
| 폴더 100개에 담긴 파일 20,000개를 휴지통으로 보내기 | **9–13 ms** | 3.2 s |
| 항목 230만 개가 있는 드라이브를 이름으로 검색 | **24 ms** | |
| 파일 100,000개 폴더를 연 상태의 메모리 | **33 MB** | |
| 백그라운드에 숨겨진 상태의 메모리 | **5–18 MB** | |

<details>
<summary><b>모든 측정 결과와 측정 방법</b></summary>

#### 폴더 열기

앱을 시작한 뒤 폴더 목록이 멈출 때까지 걸린 시간입니다. 25 ms마다
`PrintWindow`로 창을 캡처하고, 500 ms 동안 변화가 없기 직전의 마지막 변화를 "준비 완료"로 봅니다. 워밍업 후 세 번 실행한 중앙값입니다.
창 / 준비 완료 / 메모리(작업 관리자 수치). 콜드 스타트 중에는 드라이브 인덱스를 불러오지 않습니다.

| 콜드 스타트 | Lince Explorer |
|---|---|
| 빈 폴더 | 124 ms / **151 ms** / **21 MB** |
| 파일 1,000개 | 120 ms / **154 ms** / **26 MB** |
| 파일 10,000개 | 123 ms / **162 ms** / **26 MB** |
| 파일 100,000개 | 123 ms / **179 ms** / **33 MB** |

| 앱이 이미 백그라운드에서 실행 중 | Lince Explorer |
|---|---|
| 빈 폴더 | 90 ms / **103 ms** / **5 MB** |
| 파일 1,000개 | 94 ms / **107 ms** / **7 MB** |
| 파일 10,000개 | 90 ms / **105 ms** / **8 MB** |
| 파일 100,000개 | 98 ms / **112 ms** / **18 MB** |

#### 복사와 삭제

- 폴더 100개에 담긴 4 KB 파일 10,000개, 번갈아 8회 실행한 중앙값: Lince Explorer 2.42 s, Windows 복사 엔진
  (파일 탐색기가 사용하는 엔진) 29–31 s. 작은 파일은 SSD에서는 16개씩, 회전식 디스크에서는 1개씩, 네트워크 드라이브에서는 4개씩 동시에 복사합니다.
- 폴더 100개에 담긴 파일 20,000개를 휴지통으로: 9–13 ms, Windows 엔진 3.2 s. 파일은 Windows와 같은 형식으로 드라이브의
  `$Recycle.Bin`에 옮겨지므로, 바탕 화면의 휴지통에서 보고 복원할 수 있습니다.

#### 검색

- 인덱스로 D: 드라이브 전체(항목 229만 개)를 이름으로 검색: 24 ms. C:의 한 폴더 아래: 8 ms.
- PC 전체에서 `fecha:hoy`(오늘) 검색, 세 드라이브의 NTFS 변경 저널 기반: 2 s 만에 결과 4,494개.
- NTFS 마스터 파일 테이블에서 바로 인덱스 생성: USB 하드 디스크의 항목 157만 개를 137 s에.

#### 어떻게 이렇게 빠른가

- 자체 Direct3D 11 창: 첫 프레임은 WARP(Windows의 CPU 렌더러, 약 10 ms)가 그리고, 그동안 그래픽 카드는 다른 스레드에서 시작됩니다.
  약 1초 뒤 그래픽 카드가 이어받지만 화면에서는 아무것도 바뀌지 않습니다.
- 아이콘과 파일 형식은 디스크에 캐시되므로 첫 프레임부터 완전한 모습입니다.
- 폴더 목록은 `GetFileInformationByHandleEx`로 가져오며(파일 100,000개에 약 28 ms), 디스크 작업은 절대 창 스레드에서 실행되지 않습니다.
- 백그라운드 상태에서는 여는 폴더의 목록을 창이 숨겨져 있는 동안 미리 읽어, 이미 그려진 상태로 보여 줍니다.

</details>

## 키보드

<details>
<summary><b>모든 단축키 보기</b></summary>

모든 단축키는 설정 › 단축키에서 변경할 수 있습니다.

| 키 | 기능 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> 또는 <kbd>F1</kbd> | 명령 팔레트 |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | 어느 앱에서든 Lince Mini |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | 검색 / 고급 검색 |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | 폴더로 이동 |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | 새 탭 / 탭 닫기 |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | 아이콘, 목록, 열, 갤러리 |
| <kbd>Space</kbd> | 빠른 보기 |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | 듀얼 패널 / 반대쪽으로 전환 |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | 양쪽 비교 / 동기화 |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | 반대쪽으로 복사 / 이동 |
| <kbd>F2</kbd> | 이름 바꾸기(여러 개 선택 시: 일괄 이름 바꾸기) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | 휴지통 / 영구 삭제 |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | 실행 취소 / 다시 실행 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | 폴더 크기 / 디스크 사용량 맵 |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | 숨긴 항목 표시 |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | 설정 |

</details>

## 설치

**설치 프로그램:** [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe)(Windows on ARM에서는
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe))를 다운로드해 실행하세요. 현재 사용자에게만 설치되므로 관리자 권한을 요구하지 않으며("모든 사용자"를 선택할 수도 있습니다),
Lince Explorer를 시작 메뉴에 추가하고 Windows 통합(마우스 오른쪽 버튼 메뉴의 "Open in Lince", Win+E, 폴더를 기본으로 Lince에서 열기)을 선택할 수 있게 해 줍니다.
다른 앱과 마찬가지로 **설정 → 앱**에서 제거할 수 있습니다.

**포터블:** [포터블 zip](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip))을 다운로드해 원하는 곳에 압축을 풀고 `lince.exe`를 실행하세요.

Windows 10 또는 11이 필요합니다. 설정은 `%APPDATA%\Lince`에, 검색 인덱스와 캐시는 `%LOCALAPPDATA%\Lince`에 저장됩니다.

Lince Explorer는 Windows 전용입니다. Direct3D 11, Windows 셸, NTFS 저널과 마스터 파일 테이블, Media Foundation,
그리고 휴지통을 기반으로 만들어졌습니다.

<a id="build-from-source"></a>

### 소스에서 빌드

[Rust](https://rustup.rs) 1.100 이상과 Visual Studio C++ 빌드 도구(Rust의 MSVC 툴체인이 링크할 때 사용)가 필요합니다.

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

설치 프로그램을 빌드하려면 [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 이상을 설치하고
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss`를 실행하세요(결과물은 `dist\`에 생성됩니다).

`v0.2.0` 같은 태그를 푸시하면 [GitHub Actions](../../.github/workflows/release.yml)가 테스트를 실행하고, x64와 ARM64를 빌드한 뒤
설치 프로그램과 포터블 zip을 릴리스에 첨부합니다.

<details>
<summary><b>프로젝트 구조</b></summary>

| 폴더 | 내용 |
|---|---|
| `src/gfx` | 창: winit, egui-winit, Direct3D 11 렌더러 |
| `src/app` | 눈에 보이는 모든 것: 탭, 보기, 미리 보기, 팔레트, 설정, 듀얼 패널, 동기화, 중복 파일 |
| `src/search` | 드라이브 인덱스, NTFS 저널, 디스크를 탐색하는 검색 |
| `src/archive` | ZIP, 7z, RAR, tar, ISO: 목록, 읽기, 압축 풀기, 편집 |
| `src/win` | Windows와 통신하는 모든 것: 목록, 아이콘, 셸 메뉴, 휴지통, 동영상, PDF, 글꼴, 3D |
| `src/core` | 테스트가 있는 순수 로직: 자연 정렬, 쿼리, 형식, 줄 단위 비교 |
| `vendor/egui-winit` | AltGr로 문자를 입력할 수 있도록 한 줄을 수정한 egui-winit |

자세한 내용(스페인어): [기능](../../docs/FUNCIONES.md), [아키텍처](../../docs/ARQUITECTURA.md), [성능](../../docs/RENDIMIENTO.md).

</details>

## 기여하기

버그 보고, 아이디어, 풀 리퀘스트를 환영합니다. [CONTRIBUTING.md](../../CONTRIBUTING.md)를 참고하세요. 보안 문제는
[SECURITY.md](../../SECURITY.md)에 안내된 대로 비공개로 보고해 주세요.

## 감사의 말

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  그리고 `Cargo.toml`에 있는 나머지 크레이트들.
- RAR 압축 파일은 Rust로 작성된 RAR 리더인 [rarchive](https://crates.io/crates/rarchive)(MIT)로 읽습니다.
- 파일 형식 아이콘은 [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme)(MIT)에서 가져왔습니다.

## 라이선스

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Lince Explorer의 이름, 로고, 아이콘은 `docs/marca/`와 `assets/`에 있습니다.
