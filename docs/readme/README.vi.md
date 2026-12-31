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
  <b>Tiếng Việt</b> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: trình quản lý tệp mã nguồn mở cho Windows, viết bằng Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Trình quản lý tệp cho Windows không bao giờ phải chờ ổ đĩa.</b><br>
  Tìm kiếm tức thì, thẻ, hai ngăn, tệp nén mở ra như thư mục và xem trước bằng phím <kbd>Space</kbd>.<br>
  Giao diện giống Finder của macOS. Viết từ đầu bằng Rust. Mã nguồn mở.
</p>

<p align="center"><sub>Phát triển bởi <b>CloudBird Technologies</b> · Tạo bởi <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>để mở thư mục có 100.000 tệp<br><sub>0,18 s khi khởi động nguội</sub></td>
    <td align="center" width="25%"><h3>12×</h3>nhanh hơn khi sao chép 10.000 tệp nhỏ<br><sub>2,4 s, công cụ của Windows: 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>để đưa 20.000 tệp vào Thùng rác<br><sub>công cụ của Windows: 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>để tìm 2,3 triệu tệp theo tên<br><sub>bằng chỉ mục riêng cho các ổ đĩa của bạn</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Phiên bản mới nhất" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Lượt tải" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 và 11, x64 và ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Viết bằng Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Giấy phép MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Tải về cho Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Tải về cho Windows on ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Biên dịch từ mã nguồn" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Trình cài đặt cho Windows 10 và 11, không cần quyền quản trị viên. Không muốn cài đặt? Hãy tải <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">bản zip di động</a>.</sub>
</p>

> [!NOTE]
> **Hiện tại giao diện chỉ có tiếng Tây Ban Nha.** Bản dịch cho chính ứng dụng đã nằm trong kế hoạch; trang này có sẵn bằng 23 ngôn ngữ.
> Lần đầu chạy, Windows SmartScreen có thể báo "Windows đã bảo vệ PC của bạn" vì ứng dụng chưa được ký mã: hãy bấm
> **Thông tin thêm**, rồi bấm **Vẫn chạy**.

## Có gì mới trong 0.1.0

Bản phát hành công khai đầu tiên:

- **Tìm kiếm tức thì** trên toàn bộ ổ đĩa bằng chỉ mục tên riêng, luôn được cập nhật nhờ nhật ký thay đổi NTFS, kèm bộ lọc (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, biểu thức chính quy `re:`) và tìm kiếm đã lưu.
- **Bốn kiểu xem**: biểu tượng có hình thu nhỏ, danh sách, cột và thư viện ảnh, cùng với thẻ, thanh bên, nhãn màu và chế độ sáng hoặc tối.
- **Xem trước** trong ngăn bên và Xem nhanh bằng <kbd>Space</kbd>: ảnh, video và âm thanh có tiếng, PDF, Word, Excel và PowerPoint, **mã nguồn có tô màu cú pháp**, **phông chữ** mà không cần cài đặt và **mô hình 3D** (STL và OBJ) xoay theo chuyển động chuột.
- **Tệp nén như thư mục**: ZIP, 7z, RAR, tar và ISO. ZIP, 7z và tar có thể chỉnh sửa trực tiếp bên trong; tạo ZIP hoặc 7z có mật khẩu AES-256.
- **Hai ngăn** để so sánh hai thư mục và **đồng bộ chỉ trong một bước** (một chiều, chiều ngược lại, hai chiều hoặc nhân bản).
- **Hàng đợi sao chép** có tạm dừng, tốc độ và xử lý xung đột, cùng **hoàn tác** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) cho hầu hết mọi thao tác.
- **Tìm tệp trùng lặp**, **bản đồ dung lượng ổ đĩa** và **gửi tệp qua lại với điện thoại** qua mạng nội bộ bằng mã QR.
- **Mọi phím tắt đều có thể thay đổi**, và trình đọc màn hình (Trình tường thuật, NVDA) đọc được giao diện.

Danh sách đầy đủ có trong [CHANGELOG.md](../../CHANGELOG.md).

## Ảnh chụp màn hình

| | |
|---|---|
| ![Danh sách có xem trước](../../docs/capturas/principal.png) **Danh sách** với ngăn xem trước | ![Biểu tượng có hình thu nhỏ](../../docs/capturas/iconos.png) **Biểu tượng** có hình thu nhỏ |
| ![Thư viện ảnh](../../docs/capturas/galeria.png) **Thư viện ảnh**: một ảnh xem trước lớn và một dải hình thu nhỏ | ![Cột](../../docs/capturas/columnas.png) **Cột**, giống Finder |
| ![Chế độ tối với mã nguồn](../../docs/capturas/oscuro-codigo.png) **Chế độ tối** và mã nguồn có màu | ![Xem nhanh](../../docs/capturas/vista-rapida-codigo.png) **Xem nhanh** bằng <kbd>Space</kbd> |
| ![Mô hình 3D](../../docs/capturas/modelo-3d.png) **Mô hình 3D** xoay theo chuột | ![Video](../../docs/capturas/video.png) **Video** tua bằng cách di chuột |
| ![So sánh](../../docs/capturas/comparar.png) **Hai ngăn** so sánh hai thư mục | ![Đồng bộ](../../docs/capturas/sincronizar.png) **Đồng bộ** trong một bước |
| ![Tệp trùng lặp](../../docs/capturas/duplicados.png) **Tệp trùng lặp** theo tên, kích thước và nội dung | ![Bản đồ ổ đĩa](../../docs/capturas/mapa.png) **Bản đồ dung lượng ổ đĩa** |
| ![Bảng lệnh](../../docs/capturas/paleta.png) **Bảng lệnh** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Phím tắt](../../docs/capturas/atajos.png) **Phím tắt tùy chỉnh được** |

## Nhanh đến mức nào

Đo trên một máy tính (Ryzen, SSD NVMe, NVIDIA GT 1030, Windows 11), so với công cụ có sẵn của Windows.

| Tác vụ | Lince Explorer | Công cụ của Windows |
|---|--:|--:|
| Mở thư mục 100.000 tệp, ứng dụng chạy nền | **112 ms** | |
| Mở thư mục 100.000 tệp, khởi động nguội | **179 ms** | |
| Sao chép 10.000 tệp 4 KB trong 100 thư mục | **2,4 s** | 30 s |
| Đưa 20.000 tệp trong 100 thư mục vào Thùng rác | **9–13 ms** | 3,2 s |
| Tìm theo tên trên ổ đĩa có 2,3 triệu mục | **24 ms** | |
| Bộ nhớ khi đang mở thư mục 100.000 tệp | **33 MB** | |
| Bộ nhớ khi ẩn chạy nền | **5–18 MB** | |

<details>
<summary><b>Toàn bộ số đo và cách đo</b></summary>

#### Mở một thư mục

Thời gian từ lúc khởi động ứng dụng đến khi danh sách của thư mục đứng yên: cửa sổ được chụp bằng
`PrintWindow` mỗi 25 ms và "sẵn sàng" là thay đổi cuối cùng trước 500 ms không có thay đổi. Trung vị của ba lần chạy sau một lần khởi động làm nóng.
Cửa sổ / sẵn sàng / bộ nhớ (số liệu của Trình quản lý tác vụ). Chỉ mục ổ đĩa không được tải khi khởi động nguội.

| Khởi động nguội | Lince Explorer |
|---|---|
| Thư mục trống | 124 ms / **151 ms** / **21 MB** |
| 1.000 tệp | 120 ms / **154 ms** / **26 MB** |
| 10.000 tệp | 123 ms / **162 ms** / **26 MB** |
| 100.000 tệp | 123 ms / **179 ms** / **33 MB** |

| Ứng dụng đã chạy nền | Lince Explorer |
|---|---|
| Thư mục trống | 90 ms / **103 ms** / **5 MB** |
| 1.000 tệp | 94 ms / **107 ms** / **7 MB** |
| 10.000 tệp | 90 ms / **105 ms** / **8 MB** |
| 100.000 tệp | 98 ms / **112 ms** / **18 MB** |

#### Sao chép và xóa

- 10.000 tệp 4 KB trong 100 thư mục, 8 lượt xen kẽ, trung vị: Lince Explorer 2,42 s, công cụ sao chép của Windows
  (công cụ mà File Explorer dùng) 29–31 s. Tệp nhỏ được sao chép 16 tệp cùng lúc trên SSD, từng tệp một trên ổ đĩa quay và 4 tệp cùng lúc trên ổ mạng.
- 20.000 tệp trong 100 thư mục vào Thùng rác: 9–13 ms, công cụ của Windows 3,2 s. Tệp được chuyển vào
  `$Recycle.Bin` của ổ đĩa theo đúng định dạng Windows dùng, nên Thùng rác trên màn hình nền vẫn thấy và khôi phục được.

#### Tìm kiếm

- Theo tên trên toàn bộ ổ D: (2,29 triệu mục) bằng chỉ mục: 24 ms. Trong một thư mục của C:: 8 ms.
- `fecha:hoy` (hôm nay) trên toàn máy, từ nhật ký thay đổi NTFS của ba ổ đĩa: 4.494 kết quả trong 2 s.
- Tạo chỉ mục trực tiếp từ Bảng tệp chính (MFT) của NTFS: 1,57 triệu mục trên ổ cứng USB trong 137 s.

#### Vì sao lại nhanh như vậy

- Cửa sổ Direct3D 11 riêng: khung hình đầu tiên được vẽ bằng WARP (trình kết xuất CPU của Windows, ~10 ms) trong khi card đồ họa khởi động
  ở một luồng khác, và khoảng một giây sau card đồ họa tiếp quản mà màn hình không thay đổi gì.
- Biểu tượng và loại tệp được lưu đệm trên ổ đĩa, nên khung hình đầu tiên đã đầy đủ.
- Thư mục được liệt kê bằng `GetFileInformationByHandleEx` (100.000 tệp trong ~28 ms), và không có thao tác ổ đĩa nào chạy trên luồng của cửa sổ.
- Khi chạy nền, thư mục bạn mở được liệt kê ngay lúc cửa sổ còn ẩn và hiện ra khi đã vẽ xong.

</details>

## Ứng dụng làm được gì

- **Duyệt tệp.** Thẻ có thể ghim, đổi tên và sắp xếp lại, lùi và tiến bằng nút bên của chuột, hai ngăn, kiểu xem biểu tượng, danh sách, cột
  và thư viện ảnh, ngăn xem trước, nhãn màu, "This PC", Thùng rác và thư mục chia sẻ qua mạng.
- **Tìm kiếm.** Chỉ mục tên cho các ổ đĩa (giống Everything), luôn cập nhật nhờ nhật ký NTFS, với bộ lọc theo loại, kích thước,
  ngày, đường dẫn, nội dung và biểu thức chính quy, cùng các tìm kiếm đã lưu trên thanh bên.
- **Tệp.** Hoàn tác và làm lại, đổi tên hàng loạt có xem trước, tính kích thước thư mục khi cần, menu chuột phải đầy đủ của Windows, kéo thả với
  mọi ứng dụng khác và hàng đợi sao chép có tạm dừng và xử lý xung đột.
- **Tệp nén.** ZIP, 7z, RAR, tar và ISO mở ra như thư mục; ZIP, 7z và tar có thể chỉnh sửa trực tiếp bên trong.
- **Công cụ.** So sánh và đồng bộ hai thư mục, tìm tệp trùng lặp, bản đồ dung lượng ổ đĩa và gửi tệp qua lại với điện thoại qua Wi-Fi.
- **Windows.** Tùy chọn thêm "Mở bằng Lince" vào menu chuột phải, <kbd>Win</kbd>+<kbd>E</kbd> và mở mọi thư mục bằng Lince
  Explorer. Chỉ thay đổi `HKEY_CURRENT_USER` và có thể hoàn tác trong Cài đặt.
- **Chạy nền.** Đóng cửa sổ thì ứng dụng vẫn ẩn với rất ít bộ nhớ, nên mở lại gần như ngay lập tức.

<details>
<summary><b>Bàn phím</b></summary>

Mọi phím tắt đều có thể thay đổi trong Cài đặt › Phím tắt.

| Phím | Chức năng |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> hoặc <kbd>F1</kbd> | Bảng lệnh (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> từ bất kỳ ứng dụng nào) |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Tìm kiếm / tìm kiếm nâng cao |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Đi đến thư mục |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Thẻ mới / đóng thẻ |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Biểu tượng, danh sách, cột, thư viện ảnh |
| <kbd>Space</kbd> | Xem nhanh |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Hai ngăn / chuyển sang ngăn kia |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | So sánh / đồng bộ hai bên |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Sao chép / di chuyển sang bên kia |
| <kbd>F2</kbd> | Đổi tên (khi chọn nhiều: đổi tên hàng loạt) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | Thùng rác / xóa vĩnh viễn |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Hoàn tác / làm lại |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Kích thước thư mục / bản đồ dung lượng ổ đĩa |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Hiện mục ẩn |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Cài đặt |

</details>

## Cài đặt

**Trình cài đặt:** tải [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (hoặc
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) cho Windows on ARM) rồi chạy. Trình cài đặt chỉ cài cho tài khoản
của bạn nên không yêu cầu quyền quản trị viên (bạn có thể chọn "tất cả người dùng"), thêm Lince Explorer vào menu
Start và cho bạn chọn cách tích hợp với Windows: "Open in Lince" trong menu chuột phải, Win+E và mở thư mục theo mặc định.
Gỡ cài đặt trong **Cài đặt → Ứng dụng** như mọi ứng dụng khác.

**Di động:** tải [bản zip di động](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), giải nén ở bất kỳ đâu và mở `lince.exe`.

Cần Windows 10 hoặc 11. Cài đặt nằm trong `%APPDATA%\Lince`, còn chỉ mục tìm kiếm và bộ đệm nằm trong `%LOCALAPPDATA%\Lince`.

Lince Explorer chỉ dành cho Windows: ứng dụng được xây dựng trên Direct3D 11, Windows shell, nhật ký NTFS và Bảng tệp chính, Media Foundation
và Thùng rác.

<a id="build-from-source"></a>

### Biên dịch từ mã nguồn

Bạn cần [Rust](https://rustup.rs) 1.100 trở lên và bộ công cụ biên dịch Visual Studio C++ (toolchain MSVC của Rust dùng chúng để liên kết).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Để tạo trình cài đặt, hãy cài [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 trở lên rồi chạy
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (kết quả nằm trong `dist\`).

Khi đẩy một thẻ như `v0.2.0`, [GitHub Actions](../../.github/workflows/release.yml) sẽ chạy kiểm thử, biên dịch bản x64 và ARM64 rồi đính kèm
các trình cài đặt và tệp zip di động vào bản phát hành.

<details>
<summary><b>Cấu trúc dự án</b></summary>

| Thư mục | Nội dung |
|---|---|
| `src/gfx` | Cửa sổ: winit, egui-winit và trình kết xuất Direct3D 11 |
| `src/app` | Mọi thứ bạn nhìn thấy: thẻ, kiểu xem, xem trước, bảng lệnh, cài đặt, hai ngăn, đồng bộ, tệp trùng lặp |
| `src/search` | Chỉ mục ổ đĩa, nhật ký NTFS và tìm kiếm bằng cách duyệt ổ đĩa |
| `src/archive` | ZIP, 7z, RAR, tar và ISO: liệt kê, đọc, giải nén, chỉnh sửa |
| `src/win` | Mọi thứ giao tiếp với Windows: liệt kê, biểu tượng, menu shell, Thùng rác, video, PDF, phông chữ, 3D |
| `src/core` | Logic thuần có kiểm thử: sắp xếp tự nhiên, truy vấn, định dạng, so sánh theo dòng |
| `vendor/egui-winit` | egui-winit với bản sửa một dòng để AltGr gõ được chữ |

Chi tiết hơn (bằng tiếng Tây Ban Nha): [tính năng](../../docs/FUNCIONES.md), [kiến trúc](../../docs/ARQUITECTURA.md), [hiệu năng](../../docs/RENDIMIENTO.md).

</details>

## Đóng góp

Chúng tôi hoan nghênh báo lỗi, ý tưởng và pull request: xem [CONTRIBUTING.md](../../CONTRIBUTING.md). Vui lòng báo cáo các vấn đề bảo mật một cách riêng tư
theo hướng dẫn trong [SECURITY.md](../../SECURITY.md).

## Lời cảm ơn

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  và các crate còn lại trong `Cargo.toml`.
- Tệp RAR được đọc bằng [rarchive](https://crates.io/crates/rarchive) (MIT), một trình đọc RAR viết bằng Rust.
- Biểu tượng loại tệp lấy từ [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Giấy phép

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Tên, logo và biểu tượng của Lince Explorer nằm trong `docs/marca/` và `assets/`.
