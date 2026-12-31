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

## 0.1.0의 새로운 기능

첫 번째 공개 릴리스:

- **즉각적인 검색**: 자체 파일 이름 인덱스로 드라이브 전체를 검색하며, NTFS 변경 저널로 인덱스를 항상 최신 상태로 유지합니다. 필터(`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, `re:` 정규식)와 저장된 검색도 지원합니다.
- **네 가지 보기**: 썸네일이 있는 아이콘, 목록, 열, 갤러리. 탭, 사이드바, 색상 태그, 라이트 또는 다크 모드도 제공합니다.
- 측면 패널의 **미리 보기**와 <kbd>Space</kbd>로 여는 빠른 보기: 사진, 소리가 나는 동영상과 오디오, PDF, Word, Excel, PowerPoint, **구문 강조가 적용된 코드**, 설치 없이 보는 **글꼴**, 마우스를 움직이면 회전하는 **3D 모델**(STL 및 OBJ).
- **폴더처럼 열리는 압축 파일**: ZIP, 7z, RAR, tar, ISO. ZIP, 7z, tar는 내부를 직접 편집할 수 있고, AES-256 암호가 걸린 ZIP 또는 7z를 만들 수 있습니다.
- **듀얼 패널**로 두 폴더를 비교하고 **한 번에 동기화**(단방향, 역방향, 양방향 또는 미러).
- 일시 중지, 속도 표시, 충돌 처리가 가능한 **복사 대기열**과, 거의 모든 작업의 **실행 취소**(<kbd>Ctrl</kbd>+<kbd>Z</kbd>).
- **중복 파일 찾기**, **디스크 사용량 맵**, QR 코드를 이용해 로컬 네트워크로 **휴대폰과 파일 주고받기**.
- **모든 키보드 단축키를 변경할 수 있으며**, 화면 낭독기(내레이터, NVDA)가 인터페이스를 읽을 수 있습니다.

전체 목록은 [CHANGELOG.md](../../CHANGELOG.md)에 있습니다.

## 스크린샷

| | |
|---|---|
| ![미리 보기가 있는 목록](../../docs/capturas/principal.png) 미리 보기 창이 있는 **목록** | ![썸네일이 있는 아이콘](../../docs/capturas/iconos.png) 썸네일이 있는 **아이콘** |
| ![갤러리](../../docs/capturas/galeria.png) **갤러리**: 큰 미리 보기와 썸네일 줄 | ![열](../../docs/capturas/columnas.png) Finder와 같은 **열** 보기 |
| ![다크 모드와 코드](../../docs/capturas/oscuro-codigo.png) **다크 모드**와 색상이 입혀진 코드 | ![빠른 보기](../../docs/capturas/vista-rapida-codigo.png) <kbd>Space</kbd>로 **빠른 보기** |
| ![3D 모델](../../docs/capturas/modelo-3d.png) 마우스로 회전하는 **3D 모델** | ![동영상](../../docs/capturas/video.png) 마우스를 움직여 탐색하는 **동영상** |
| ![비교](../../docs/capturas/comparar.png) 두 폴더를 비교하는 **듀얼 패널** | ![동기화](../../docs/capturas/sincronizar.png) 한 번에 **동기화** |
| ![중복 파일](../../docs/capturas/duplicados.png) 이름, 크기, 내용으로 찾는 **중복 파일** | ![디스크 맵](../../docs/capturas/mapa.png) **디스크 사용량 맵** |
| ![명령 팔레트](../../docs/capturas/paleta.png) **명령 팔레트**(<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![단축키](../../docs/capturas/atajos.png) **변경 가능한 단축키** |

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

## 주요 기능

- **탐색.** 고정, 이름 변경, 순서 변경이 가능한 탭, 마우스 측면 버튼으로 뒤로/앞으로, 듀얼 패널, 아이콘, 목록, 열,
  갤러리 보기, 미리 보기 창, 색상 태그, "내 PC", 휴지통, 네트워크 공유.
- **검색.** 드라이브의 파일 이름 인덱스(Everything처럼)를 NTFS 저널로 최신 상태로 유지하고, 형식, 크기,
  날짜, 경로, 내용, 정규식 필터와 사이드바의 저장된 검색을 제공합니다.
- **파일.** 실행 취소와 다시 실행, 미리 보기가 있는 일괄 이름 바꾸기, 필요할 때 계산하는 폴더 크기, Windows 전체 컨텍스트 메뉴, 다른 모든 앱과의
  끌어서 놓기, 일시 중지와 충돌 처리가 가능한 복사 대기열.
- **압축 파일.** ZIP, 7z, RAR, tar, ISO가 폴더처럼 열립니다. ZIP, 7z, tar는 내부를 직접 편집할 수 있습니다.
- **도구.** 두 폴더 비교 및 동기화, 중복 파일 찾기, 디스크 사용량 맵, Wi-Fi로 휴대폰과 파일 주고받기.
- **Windows 통합.** 선택적으로 컨텍스트 메뉴의 "Lince에서 열기", <kbd>Win</kbd>+<kbd>E</kbd>, 모든 폴더를 Lince
  Explorer로 열기. `HKEY_CURRENT_USER`만 건드리며 설정에서 되돌릴 수 있습니다.
- **백그라운드.** 창을 닫아도 아주 적은 메모리로 숨겨진 채 남아 있어, 다시 열 때 거의 즉시 열립니다.

<details>
<summary><b>키보드</b></summary>

모든 단축키는 설정 › 단축키에서 변경할 수 있습니다.

| 키 | 기능 |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> 또는 <kbd>F1</kbd> | 명령 팔레트(어느 앱에서든 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>) |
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
