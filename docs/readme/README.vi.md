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

## Có gì mới trong 0.1.13

- **Lince Mini**: nhấn <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> trong bất kỳ ứng dụng nào, tìm một tệp rồi kéo thẳng nó vào Premiere, Blender hoặc trình soạn thảo mã của bạn.
- **Thao tác hợp với thứ bạn chọn**: hình ảnh (chuyển đổi, đổi kích thước, nén, siêu dữ liệu, so sánh), tệp nén (xem bên trong, giải nén tại đây, kiểm tra) và dự án mã nguồn (terminal, trình soạn thảo, trạng thái Git và các thay đổi).
- **Nhận diện thư mục**: cho thư mục màu, huy hiệu, biểu tượng và hình nền riêng.

Danh sách đầy đủ có trong [CHANGELOG.md](../../CHANGELOG.md).

## Tính năng

### Giao diện và cảm giác như Windows 11

Thẻ nằm trên cùng, thanh công cụ trải dài hết cửa sổ và thanh bên chứa mục yêu thích, các ổ đĩa (với thanh cho biết ổ đã đầy bao nhiêu), mạng và nhãn màu. Chế độ sáng, chế độ tối hoặc theo Windows.

**Thanh địa chỉ.** Nhấp vào tên thư mục (hoặc nhấn <kbd>Ctrl</kbd>+<kbd>L</kbd>) rồi gõ một đường dẫn. Các thư mục gần đây hiện ra trong danh sách thả xuống, và khi bạn gõ, các thư mục con khớp sẽ được gợi ý: <kbd>↑</kbd>/<kbd>↓</kbd> để chọn, <kbd>Tab</kbd> để hoàn tất, <kbd>Enter</kbd> để đi tới. Thanh này cũng nhận `%VARIABLES%`, đường dẫn mạng và các lệnh như `cmd` hoặc `code .`.

![Thanh địa chỉ với thư mục gần đây và gợi ý](../capturas/barra-direcciones.png)

**Thanh lệnh.** Thư mục hoặc tài liệu văn bản mới, cắt, sao chép, dán, đổi tên, chia sẻ và xóa, cùng các menu **Sắp xếp** và **Xem**. Mục bạn chọn sẽ thêm các thao tác riêng của nó, giống Windows: *Đặt làm hình nền màn hình* và *Xoay trái/phải* cho ảnh, *Giải nén tất cả* cho tệp nén.

![Thanh lệnh với menu Sắp xếp](../capturas/barra-comandos.png)

### Bốn cách xem một thư mục

**Danh sách** với các cột có thể sắp xếp và đổi kích thước, cùng ngăn chi tiết ở bên phải.

![Kiểu xem danh sách với ngăn chi tiết](../capturas/principal.png)

**Biểu tượng** với hình thu nhỏ thật: ảnh, video, PDF, tài liệu Office và mô hình 3D. Mỗi tệp giữ nguyên biểu tượng hoặc hình thu nhỏ quen thuộc, với một huy hiệu nhỏ ở góc cho biết loại tệp chỉ trong một cái nhìn (hơn 1.100 phần mở rộng, theo phong cách Material Icon Theme).

![Biểu tượng với hình thu nhỏ và huy hiệu loại tệp](../capturas/iconos.png)

**Kích thước biểu tượng giống Windows**: cực lớn, lớn, vừa và nhỏ, từ menu Xem, hoặc bất kỳ kích thước nào ở giữa bằng <kbd>Ctrl</kbd> + con lăn chuột hay thanh trượt trên thanh trạng thái.

![Biểu tượng cực lớn và menu Xem](../capturas/tamanos-iconos.png)

**Cột**, giống Finder trên macOS: mỗi thư mục mở ra ở cột kế tiếp, và cột cuối cùng xem trước tệp.

![Kiểu xem cột với bản xem trước JSON](../capturas/columnas.png)

**Thư viện ảnh**: bản xem trước lớn ở trên và một dải hình thu nhỏ ở dưới, để lướt qua ảnh bằng <kbd>←</kbd> và <kbd>→</kbd>.

![Kiểu xem thư viện ảnh](../capturas/galeria.png)

### Xem trước gần như mọi thứ, không cần mở ứng dụng khác

Ngăn chi tiết hiển thị tệp, còn <kbd>Space</kbd> mở nó ở kích thước lớn (Xem nhanh, Quick Look). Không cần cài thêm chương trình nào khác.

**Mô hình 3D** (glTF/GLB, FBX, 3MF, STL và OBJ) xoay khi bạn di chuột qua. Tệp 3MF từ Bambu Studio, PrusaSlicer hoặc Cura hiển thị hình ảnh đi kèm bên trong.

![Mô hình 3D trong ngăn chi tiết](../capturas/modelo-3d.png)

**PDF** với đầy đủ các trang, cùng Word, Excel và PowerPoint.

![Một tệp PDF trong ngăn chi tiết](../capturas/pdf.png)

**Video và âm thanh** phát có tiếng; trong kiểu xem biểu tượng, di chuột qua một video sẽ tua qua nội dung, giống trên YouTube.

![Một video trong ngăn chi tiết](../capturas/video.png)

**Mã nguồn có tô màu cú pháp** (khoảng 30 ngôn ngữ) và văn bản, trong ngăn hoặc bằng <kbd>Space</kbd>.

![Xem nhanh một tệp JavaScript](../capturas/vista-rapida-codigo.png)

**Phông chữ** mà không cần cài đặt, kèm tên và tác giả.

![Xem trước phông chữ](../capturas/fuente.png)

### Tệp nén mở ra như thư mục

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) và ISO mở bằng nhấp đúp và bạn duyệt chúng như mọi thư mục khác, có hình thu nhỏ và xem trước bên trong. ZIP, 7z và tar có thể thay đổi trực tiếp bên trong: dán, đổi tên, xóa hoặc thêm thư mục. Tệp nén có mật khẩu chỉ hỏi một lần.

![Bên trong một tệp ZIP, có hình thu nhỏ](../capturas/zip.png)

RAR được đọc bằng một trình đọc viết bằng Rust; không cần WinRAR.

![Bên trong một tệp RAR, có xem trước mã nguồn](../capturas/rar.png)

**Nén** thành ZIP hoặc 7z, với mật khẩu AES-256 tùy chọn.

![Nén ba bức ảnh](../capturas/comprimir.png)

### Tìm kiếm

**Tìm kiếm tức thì** trên toàn bộ ổ đĩa: Lince giữ chỉ mục tên tệp riêng (giống Everything) và cập nhật nó từ nhật ký thay đổi NTFS. Tìm trong thư mục này, trong các thư mục con hoặc ở mọi nơi.

![Kết quả tìm kiếm](../capturas/buscar.png)

**Tìm kiếm nâng cao** bằng nút lọc trong ô tìm kiếm (hoặc <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>): loại, kích thước, ngày, đường dẫn, văn bản bên trong tệp và biểu thức chính quy, dưới dạng các thẻ lọc để nhấp hoặc từ khóa để gõ (`tipo:imagen tamaño:>60kb`). Lưu một tìm kiếm và nó sẽ nằm lại trên thanh bên.

![Tìm kiếm nâng cao với bộ lọc](../capturas/busqueda-avanzada.png)

### Công cụ

Mọi thứ chỉ cách một cú nhấp trong menu **Công cụ** (biểu tượng cờ lê), mỗi mục có một dòng mô tả công dụng.

![Menu Công cụ](../capturas/herramientas.png)

**Hai ngăn và so sánh.** Hai thư mục đặt cạnh nhau (<kbd>Ctrl</kbd>+<kbd>D</kbd>), để sao chép hoặc di chuyển qua lại. *So sánh* đánh dấu những gì chỉ có ở một bên hoặc khác nhau.

![So sánh hai thư mục](../capturas/comparar.png)

**Đồng bộ** chỉ trong một bước: trái sang phải, phải sang trái, hai chiều hoặc nhân bản. Ứng dụng cho thấy những gì sẽ được sao chép trước khi thực hiện.

![Đồng bộ hai thư mục](../capturas/sincronizar.png)

**Tìm tệp trùng lặp**: các tệp có cùng tên, kích thước và nội dung, được nhóm theo dung lượng bạn sẽ lấy lại được. Giữ bản cũ nhất hoặc mới nhất và chuyển phần còn lại vào Thùng rác.

![Tệp trùng lặp](../capturas/duplicados.png)

**Bản đồ dung lượng ổ đĩa**: các hình chữ nhật to bằng dung lượng chúng chiếm, tô màu theo loại, kèm chú giải. Nhấp vào một thư mục để đi vào.

![Bản đồ dung lượng ổ đĩa](../capturas/mapa.png)

**Kích thước thư mục** khi cần, ngay trong danh sách (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![Kích thước thư mục trong danh sách](../capturas/tamanos-carpetas.png)

**Điện thoại qua Wi-Fi.** Quét mã QR bằng điện thoại và gửi ảnh, video sang PC, hoặc chọn tệp trên PC để tải về điện thoại. Không có gì đi qua internet và không cần cài ứng dụng nào trên điện thoại.

![Nhận tệp từ điện thoại](../capturas/telefono.png)

**Nhãn màu** cho bất kỳ tệp hay thư mục nào, được liệt kê trên thanh bên để xem tất cả tệp mang một nhãn.

![Nhãn màu](../capturas/etiquetas.png)

**Đổi tên hàng loạt** (<kbd>F2</kbd> khi đã chọn nhiều tệp): tìm và thay thế, thêm vào trước hoặc sau, đánh số, có xem trước từng tên mới.

![Đổi tên hàng loạt](../capturas/renombrar.png)

### Dọn gọn và bảo vệ

**Tổ chức** (thanh lệnh, cạnh Sắp xếp và Xem): tạo một thư mục cho mỗi loại tệp và chuyển các tệp rải rác vào đó, theo phần mở rộng (`pdf`, `html`, `jpg`…) hoặc theo nhóm (Hình ảnh, Tài liệu, Video, Mã nguồn, Mô hình 3D…). Bạn thấy từng thư mục trước khi có gì được di chuyển, các tệp đang tải xuống hoặc đang mở sẽ được giữ nguyên, và <kbd>Ctrl</kbd>+<kbd>Z</kbd> đưa mọi thứ về chỗ cũ.

![Tổ chức một thư mục theo loại tệp](../capturas/organizar.png)

**Kệ** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>, hoặc kéo tệp thả vào): một khay chứa tệp từ các thư mục khác nhau. Sau đó sao chép hoặc di chuyển tất cả vào thư mục bạn đang mở, hoặc kéo chúng cùng lúc vào bất kỳ ứng dụng nào.

![Kệ chứa tệp từ nhiều thư mục](../capturas/estante.png)

**Quy tắc tự động**: "mọi thứ rơi vào Tải xuống, nếu là PDF, sẽ chuyển tới Tài liệu\PDF\\{año}". Mỗi tệp được di chuyển khi đã tải xong, lúc Lince đang mở hoặc chạy nền; quy tắc cũng có thể sao chép thay vì di chuyển, khớp theo một phần tên và áp dụng cho những gì đã có sẵn. Mọi lần di chuyển đều có thể hoàn tác.

![Quy tắc tự động](../capturas/reglas.png)

**Két mã hóa** (Mới › Két mã hóa): một thư mục được bảo vệ bằng mật khẩu, mở ra như mọi thư mục khác, bên trong vẫn có xem trước, kéo thả và đổi tên. Khi đóng, nội dung và cả tên tệp đều được mã hóa (AES-256). Két tự đóng khi Lince chuyển xuống nền, và các tệp mở từ két sẽ bị xóa khỏi thư mục tạm. Đây là một tệp 7z tiêu chuẩn, nên 7-Zip cũng mở được nếu có mật khẩu.

![Bên trong một két đang mở](../capturas/boveda.png)

**Phiên bản trước** của một tệp (nhấp chuột phải › Phiên bản trước): các bản sao mà Windows vốn đã lưu, từ Lịch sử Tệp và ảnh chụp nhanh ổ đĩa. Mở một bản, lưu nó cạnh tệp, hoặc khôi phục (bản hiện tại sẽ vào Thùng rác). Nếu Windows không lưu bản sao, Lince sẽ hướng dẫn cách bật Lịch sử Tệp.

![Các phiên bản trước của một tệp](../capturas/versiones.png)

### Lince Mini

Nhấn <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> khi bạn đang dựng video, tạo mô hình trong Blender hay viết mã: một cửa sổ Lince nhỏ hiện ra cạnh con trỏ chuột, nằm trên mọi thứ. Gõ để tìm tệp (hoặc duyệt từ kệ, các thư mục gần đây và các vị trí) rồi kéo thẳng nó vào ứng dụng bạn đang dùng. Không phải chuyển cửa sổ, không cần mở cả trình quản lý tệp, không mất tập trung. <kbd>Ctrl</kbd>+nhấp để chọn nhiều tệp và kéo cùng lúc, <kbd>Enter</kbd> để mở, <kbd>Ctrl</kbd>+<kbd>Enter</kbd> để hiện tệp trong Lince đầy đủ, còn <kbd>Esc</kbd> hoặc nhấp vào bất kỳ chỗ nào khác sẽ đưa mọi thứ về như cũ.

![Lince Mini](../capturas/mini.png)

### Thao tác hợp với thứ bạn chọn

Nhấp chuột phải (hoặc nút xuất hiện trên thanh lệnh) đưa những gì hợp lý với lựa chọn lên đầu, không có menu con và không có tùy chọn không dùng được:

- **Hình ảnh**: chuyển sang PNG, JPG, WebP, BMP, TIFF hoặc GIF; đổi kích thước theo phần trăm hoặc về kích thước tối đa; nén thành JPG; sửa tiêu đề, tác giả, thẻ, nhận xét và xếp hạng; xóa dữ liệu máy ảnh, GPS và các siêu dữ liệu khác mà không nén lại; so sánh hai ảnh cạnh nhau. Luôn có một tệp mới được tạo cạnh tệp gốc, và <kbd>Ctrl</kbd>+<kbd>Z</kbd> sẽ xóa nó.
- **Tệp nén**: xem bên trong, giải nén tại đây (không có thư mục thừa), giải nén vào một thư mục, và kiểm tra xem có gì bị hỏng không.
- **Dự án mã nguồn** (Rust, Node.js, Python, .NET, Go, Unity… hoặc bất kỳ kho Git nào): mở terminal, mở thư mục trong VS Code, Cursor, VSCodium hoặc Zed, xem trạng thái Git (nhánh, các tệp đã thay đổi, commit gần nhất) và các thay đổi, có tô màu.

![Thao tác hình ảnh trên thanh lệnh](../capturas/acciones-imagen.png)

![Đổi kích thước ba ảnh cùng lúc](../capturas/redimensionar.png)

![Thao tác với tệp nén](../capturas/acciones-zip.png)

![Các thay đổi Git của một dự án](../capturas/git.png)

### Thư mục của bạn, theo cách của bạn

**Tùy chỉnh thư mục** (nhấp chuột phải vào một thư mục): một màu, một huy hiệu (hình ảnh, nhạc, mã, Git, Blender, ổ khóa…), hình ảnh của riêng bạn làm biểu tượng, và một màu hoặc hình ảnh làm nền khi bạn mở nó. Lince tự lưu những thiết lập này, nên chúng hoạt động trên mọi ổ đĩa, không đụng đến thư mục hay tệp `desktop.ini` của nó, và đi theo thư mục khi bạn đổi tên.

![Các thư mục có màu và huy hiệu riêng](../capturas/identidad.png)

![Tùy chỉnh thư mục](../capturas/personalizar.png)

![Một thư mục có hình nền riêng](../capturas/fondo.png)

### Mọi lệnh và phím tắt

**Bảng lệnh** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): gõ điều bạn muốn làm.

![Bảng lệnh](../capturas/paleta.png)

**Cài đặt**: giao diện, nút cửa sổ ở bên phải hoặc bên trái, biểu tượng tệp, kiểu xem mặc định, tìm kiếm, điện thoại và tích hợp Windows.

![Cài đặt](../capturas/ajustes.png)

**Mọi phím tắt đều có thể thay đổi**, và một lệnh có thể có nhiều phím tắt.

![Phím tắt](../capturas/atajos.png)

### Chế độ tối

![Chế độ tối](../capturas/oscuro.png)

### Và còn nữa

- **Hoàn tác và làm lại** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) cho sao chép, di chuyển, đổi tên, xóa, thư mục mới và tệp nén.
- **Hàng đợi sao chép** có tạm dừng, tốc độ và xử lý xung đột.
- **Thẻ** có thể ghim, đổi tên và sắp xếp lại, cùng lùi và tiến bằng nút bên của chuột.
- **Mạng**: các máy tính trong mạng của bạn và thư mục chia sẻ, hoặc kết nối tới `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Menu chuột phải đầy đủ của Windows** (7-Zip, Git, phần mềm diệt virus, "Gửi tới"…) và kéo thả với mọi ứng dụng khác.
- **Tích hợp Windows** (tùy chọn): "Mở bằng Lince" trong menu chuột phải, <kbd>Win</kbd>+<kbd>E</kbd> và mở mọi thư mục bằng Lince Explorer. Chỉ thay đổi `HKEY_CURRENT_USER` và có thể hoàn tác trong Cài đặt.
- **Luôn sẵn sàng**: đóng cửa sổ thì ứng dụng vẫn ẩn với rất ít bộ nhớ, nên mở lại gần như ngay lập tức.
- **Trình đọc màn hình** (Trình tường thuật, NVDA) đọc được giao diện.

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

## Bàn phím

<details>
<summary><b>Hiện tất cả phím tắt</b></summary>

Mọi phím tắt đều có thể thay đổi trong Cài đặt › Phím tắt.

| Phím | Chức năng |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> hoặc <kbd>F1</kbd> | Bảng lệnh |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Lince Mini, từ bất kỳ ứng dụng nào |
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
