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
  <b>Bahasa Indonesia</b> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: penjelajah file sumber terbuka untuk Windows, ditulis dengan Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Penjelajah file untuk Windows yang tidak pernah menunggu disk.</b><br>
  Pencarian instan, tab, panel ganda, arsip yang terbuka seperti folder, dan pratinjau dengan <kbd>Space</kbd>.<br>
  Tampilannya seperti Finder di macOS. Ditulis dari nol dengan Rust. Sumber terbuka.
</p>

<p align="center"><sub>Dikembangkan oleh <b>CloudBird Technologies</b> · Dibuat oleh <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>untuk membuka folder berisi 100.000 file<br><sub>0,18 s dari cold start</sub></td>
    <td align="center" width="25%"><h3>12×</h3>lebih cepat menyalin 10.000 file kecil<br><sub>2,4 s, mesin bawaan Windows: 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>untuk memindahkan 20.000 file ke Recycle Bin<br><sub>mesin bawaan Windows: 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>untuk mencari 2,3 juta file berdasarkan nama<br><sub>dengan indeks drive miliknya sendiri</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Versi terbaru" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Unduhan" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 dan 11, x64 dan ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Ditulis dengan Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Lisensi MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Unduh untuk Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Unduh untuk Windows on ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Build dari kode sumber" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Penginstal untuk Windows 10 dan 11, tanpa perlu hak administrator. Tidak ingin menginstal? Unduh <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">zip portabel</a>.</sub>
</p>

> [!NOTE]
> **Untuk saat ini antarmukanya berbahasa Spanyol.** Terjemahan aplikasinya sendiri sudah direncanakan; halaman ini tersedia dalam 23 bahasa.
> Saat pertama kali dijalankan, Windows SmartScreen mungkin menampilkan "Windows protected your PC" karena aplikasi ini belum ditandatangani secara digital: klik
> **More info**, lalu **Run anyway**.

## Yang baru di 0.1.13

- **Lince Mini**: tekan <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> di aplikasi mana pun, temukan file, lalu seret langsung ke Premiere, Blender, atau editor kode Anda.
- **Tindakan yang sesuai dengan pilihan Anda**: gambar (konversi, ubah ukuran, kompres, metadata, bandingkan), arsip (lihat isinya, ekstrak di sini, periksa), dan proyek kode (terminal, editor, status dan perubahan Git).
- **Identitas folder**: beri folder warna, lencana, ikon, dan latar belakangnya sendiri.

Daftar lengkapnya ada di [CHANGELOG.md](../../CHANGELOG.md).

## Fitur

### Tampilan dan nuansa Windows 11

Tab berada di bagian paling atas, bilah alat membentang selebar jendela, dan bilah samping memuat favorit, drive (dengan bilah yang menunjukkan seberapa penuh isinya), jaringan, dan tag warna. Mode terang, mode gelap, atau mengikuti Windows.

**Bilah alamat.** Klik nama folder (atau tekan <kbd>Ctrl</kbd>+<kbd>L</kbd>) lalu ketik sebuah path. Folder terbaru Anda muncul di daftar tarik-turun, dan saat Anda mengetik, subfolder yang cocok akan disarankan: <kbd>↑</kbd>/<kbd>↓</kbd> untuk memilih, <kbd>Tab</kbd> untuk melengkapi, <kbd>Enter</kbd> untuk membuka. Bilah ini juga menerima `%VARIABLES%`, path jaringan, dan perintah seperti `cmd` atau `code .`.

![Bilah alamat dengan folder terbaru dan saran](../capturas/barra-direcciones.png)

**Bilah perintah.** Folder atau dokumen teks baru, potong, salin, tempel, ganti nama, bagikan, dan hapus, ditambah menu **Urutkan** dan **Tampilan**. Apa yang Anda pilih menambahkan tindakannya sendiri, seperti di Windows: *Jadikan latar belakang desktop* dan *Putar ke kiri/kanan* untuk gambar, *Ekstrak semua* untuk arsip.

![Bilah perintah dengan menu Urutkan](../capturas/barra-comandos.png)

### Empat cara melihat folder

**Daftar** dengan kolom yang bisa diurutkan dan diubah ukurannya, serta panel detail di sebelah kanan.

![Tampilan daftar dengan panel detail](../capturas/principal.png)

**Ikon** dengan thumbnail sungguhan: foto, video, PDF, dokumen Office, dan model 3D. Setiap file tetap memakai ikon atau thumbnail biasanya, dengan lencana kecil di pojok yang langsung menunjukkan jenisnya (lebih dari 1.100 ekstensi, dengan gaya Material Icon Theme).

![Ikon dengan thumbnail dan lencana jenis file](../capturas/iconos.png)

**Ukuran ikon seperti Windows**: ekstra besar, besar, sedang, dan kecil, dari menu Tampilan, atau ukuran apa pun di antaranya dengan <kbd>Ctrl</kbd> + roda mouse atau penggeser di bilah status.

![Ikon ekstra besar dan menu Tampilan](../capturas/tamanos-iconos.png)

**Kolom**, seperti Finder di macOS: setiap folder terbuka di kolom berikutnya, dan kolom terakhir menampilkan pratinjau file.

![Tampilan kolom dengan pratinjau JSON](../capturas/columnas.png)

**Galeri**: pratinjau besar di atas dan deretan thumbnail di bawah, untuk menelusuri foto dengan <kbd>←</kbd> dan <kbd>→</kbd>.

![Tampilan galeri](../capturas/galeria.png)

### Pratinjau hampir apa saja, tanpa membuka aplikasi lain

Panel detail menampilkan file, dan <kbd>Space</kbd> membukanya dalam ukuran besar (Quick Look). Tidak perlu menginstal program lain.

**Model 3D** (glTF/GLB, FBX, 3MF, STL, dan OBJ) berputar saat Anda menggerakkan mouse di atasnya. File 3MF dari Bambu Studio, PrusaSlicer, atau Cura menampilkan gambar yang dibawanya.

![Model 3D di panel detail](../capturas/modelo-3d.png)

**PDF** dengan semua halamannya, ditambah Word, Excel, dan PowerPoint.

![PDF di panel detail](../capturas/pdf.png)

**Video dan audio** diputar dengan suara; di tampilan ikon, menggerakkan mouse di atas video akan menggulirnya maju-mundur, seperti di YouTube.

![Video di panel detail](../capturas/video.png)

**Kode dengan pewarnaan sintaks** (sekitar 30 bahasa) dan teks, di panel atau dengan <kbd>Space</kbd>.

![Quick Look pada file JavaScript](../capturas/vista-rapida-codigo.png)

**Font** tanpa perlu menginstalnya, lengkap dengan nama dan pembuatnya.

![Pratinjau font](../capturas/fuente.png)

### Arsip terbuka seperti folder

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2), dan ISO terbuka dengan klik ganda dan bisa dijelajahi seperti folder biasa, dengan thumbnail dan pratinjau di dalamnya. ZIP, 7z, dan tar bisa diubah langsung di dalamnya: tempel, ganti nama, hapus, atau tambah folder. Arsip berkata sandi hanya memintanya sekali.

![Di dalam ZIP, dengan thumbnail](../capturas/zip.png)

RAR dibaca oleh pembaca yang ditulis dengan Rust; tidak perlu WinRAR.

![Di dalam RAR, dengan pratinjau kode](../capturas/rar.png)

**Kompres** ke ZIP atau 7z, dengan kata sandi AES-256 opsional.

![Mengompres tiga foto](../capturas/comprimir.png)

### Pencarian

**Pencarian instan** di seluruh drive: Lince menyimpan indeks nama file miliknya sendiri (seperti Everything) dan memperbaruinya dari jurnal perubahan NTFS. Cari di folder ini, di subfoldernya, atau di mana saja.

![Hasil pencarian](../capturas/buscar.png)

**Pencarian lanjutan** dengan tombol filter di kotak pencarian (atau <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>): jenis, ukuran, tanggal, path, teks di dalam file, dan ekspresi reguler, sebagai chip yang bisa diklik atau kata yang Anda ketik (`tipo:imagen tamaño:>60kb`). Simpan sebuah pencarian dan pencarian itu tetap ada di bilah samping.

![Pencarian lanjutan dengan filter](../capturas/busqueda-avanzada.png)

### Alat

Semuanya hanya sejauh satu klik di menu **Alat** (ikon kunci pas), masing-masing dengan satu baris yang menjelaskan fungsinya.

![Menu Alat](../capturas/herramientas.png)

**Panel ganda dan perbandingan.** Dua folder berdampingan (<kbd>Ctrl</kbd>+<kbd>D</kbd>), untuk menyalin atau memindahkan di antara keduanya. *Bandingkan* menandai apa yang hanya ada di satu sisi atau yang berbeda.

![Membandingkan dua folder](../capturas/comparar.png)

**Sinkronisasi** dalam satu langkah: kiri ke kanan, kanan ke kiri, dua arah, atau mirror. Apa yang akan disalin ditampilkan sebelum dijalankan.

![Menyinkronkan dua folder](../capturas/sincronizar.png)

**Pencari file duplikat**: file dengan nama, ukuran, dan isi yang sama, dikelompokkan menurut ruang yang bisa Anda kosongkan. Simpan salinan terlama atau terbaru dan kirim sisanya ke Recycle Bin.

![Duplikat](../capturas/duplicados.png)

**Peta penggunaan disk**: persegi panjang seukuran ruang yang dipakainya, diwarnai menurut jenis, dengan legenda. Klik sebuah folder untuk masuk ke dalamnya.

![Peta penggunaan disk](../capturas/mapa.png)

**Ukuran folder** sesuai permintaan di daftar (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![Ukuran folder di daftar](../capturas/tamanos-carpetas.png)

**Ponsel lewat Wi-Fi.** Pindai kode QR dengan ponsel Anda lalu kirim foto dan video ke PC, atau pilih file di PC untuk diunduh di ponsel. Tidak ada yang melewati internet dan tidak perlu aplikasi apa pun di ponsel.

![Menerima file dari ponsel](../capturas/telefono.png)

**Tag warna** untuk file atau folder apa pun, tercantum di bilah samping untuk melihat semua file dengan tag tertentu.

![Tag warna](../capturas/etiquetas.png)

**Ganti nama massal** (<kbd>F2</kbd> dengan beberapa file terpilih): cari dan ganti, tambahkan di depan atau di belakang, beri nomor, dengan pratinjau setiap nama baru.

![Ganti nama massal](../capturas/renombrar.png)

### Merapikan dan melindungi

**Rapikan** (bilah perintah, di samping Urutkan dan Tampilan): membuat satu folder untuk setiap jenis file dan memindahkan file-file lepas ke dalamnya, menurut ekstensi (`pdf`, `html`, `jpg`…) atau menurut kategori (Gambar, Dokumen, Video, Kode, Model 3D…). Anda melihat setiap folder sebelum apa pun dipindahkan, file yang masih diunduh atau sedang terbuka tetap di tempatnya, dan <kbd>Ctrl</kbd>+<kbd>Z</kbd> mengembalikan semuanya.

![Merapikan folder menurut jenis file](../capturas/organizar.png)

**Rak** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>, atau seret file ke atasnya): wadah untuk file dari folder yang berbeda-beda. Lalu salin atau pindahkan semuanya ke folder tempat Anda berada, atau seret semuanya sekaligus ke aplikasi mana pun.

![Rak berisi file dari beberapa folder](../capturas/estante.png)

**Aturan otomatis**: "apa pun yang masuk ke Unduhan, kalau PDF, dipindahkan ke Dokumen\PDF\\{año}". Setiap file dipindahkan setelah selesai diunduh, selama Lince terbuka atau berjalan di latar belakang; aturan juga bisa menyalin alih-alih memindahkan, mencocokkan sebagian nama, dan diterapkan pada file yang sudah ada. Setiap pemindahan bisa dibatalkan.

![Aturan otomatis](../capturas/reglas.png)

**Brankas terenkripsi** (Baru › Brankas terenkripsi): folder yang dilindungi kata sandi dan terbuka seperti folder lainnya, dengan pratinjau, seret dan lepas, serta ganti nama di dalamnya. Saat tertutup, isinya bahkan nama-nama filenya dienkripsi (AES-256). Brankas menutup sendiri saat Lince masuk ke latar belakang, dan file yang dibuka dari dalamnya dihapus dari folder sementara. Ini file 7z standar, jadi 7-Zip juga bisa membukanya dengan kata sandi.

![Isi brankas yang sedang terbuka](../capturas/boveda.png)

**Versi sebelumnya** dari sebuah file (klik kanan › Versi sebelumnya): salinan yang memang sudah disimpan Windows, dari Riwayat File dan snapshot volume. Buka salah satunya, simpan di samping file, atau pulihkan (file saat ini masuk ke Recycle Bin). Jika Windows tidak menyimpan salinan, aplikasi menjelaskan cara menyalakan Riwayat File.

![Versi sebelumnya dari sebuah file](../capturas/versiones.png)

### Lince Mini

Tekan <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> saat Anda sedang mengedit video, membuat model di Blender, atau menulis kode: jendela Lince kecil muncul di samping mouse, di atas semua jendela lain. Ketik untuk mencari file (atau jelajahi dari rak, folder terbaru, dan lokasi Anda) lalu seret langsung ke aplikasi yang sedang Anda pakai. Tanpa berpindah jendela, tanpa membuka penjelajah lengkap, tanpa kehilangan fokus. <kbd>Ctrl</kbd>+klik memilih beberapa file untuk diseret bersama, <kbd>Enter</kbd> membuka, <kbd>Ctrl</kbd>+<kbd>Enter</kbd> menampilkan file di Lince versi lengkap, dan <kbd>Esc</kbd> atau klik di tempat lain mengembalikan semuanya seperti semula.

![Lince Mini](../capturas/mini.png)

### Tindakan yang sesuai dengan pilihan Anda

Klik kanan (atau tombol yang muncul di bilah perintah) menaruh apa yang masuk akal untuk pilihan Anda di bagian atas, tanpa submenu dan tanpa opsi yang tidak relevan:

- **Gambar**: konversi ke PNG, JPG, WebP, BMP, TIFF, atau GIF; ubah ukuran menurut persentase atau ke ukuran maksimum; kompres sebagai JPG; edit judul, penulis, tag, komentar, dan rating; hapus data kamera, GPS, dan metadata lain tanpa kompresi ulang; bandingkan dua gambar berdampingan. File baru selalu dibuat di samping file asli, dan <kbd>Ctrl</kbd>+<kbd>Z</kbd> menghapusnya.
- **Arsip**: lihat isinya, ekstrak di sini (tanpa folder tambahan), ekstrak ke folder, dan periksa bahwa tidak ada yang rusak.
- **Proyek kode** (Rust, Node.js, Python, .NET, Go, Unity… atau repositori Git apa pun): buka terminal, buka folder di VS Code, Cursor, VSCodium, atau Zed, lihat status Git (branch, file yang berubah, commit terakhir) dan perubahannya, berwarna.

![Tindakan gambar di bilah perintah](../capturas/acciones-imagen.png)

![Mengubah ukuran tiga foto sekaligus](../capturas/redimensionar.png)

![Tindakan arsip](../capturas/acciones-zip.png)

![Perubahan Git sebuah proyek](../capturas/git.png)

### Folder Anda, sesuai selera Anda

**Sesuaikan folder** (klik kanan pada folder): warna, lencana (gambar, musik, kode, Git, Blender, gembok…), gambar Anda sendiri sebagai ikon, serta warna atau gambar sebagai latar belakang saat Anda membukanya. Lince menyimpannya sendiri, jadi fitur ini berfungsi di drive mana pun, tidak menyentuh folder maupun `desktop.ini`-nya, dan tetap mengikuti folder saat Anda mengganti namanya.

![Folder dengan warna dan lencananya sendiri](../capturas/identidad.png)

![Sesuaikan folder](../capturas/personalizar.png)

![Folder dengan latar belakangnya sendiri](../capturas/fondo.png)

### Semua perintah dan pintasan

**Palet perintah** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): ketik apa yang ingin Anda lakukan.

![Palet perintah](../capturas/paleta.png)

**Pengaturan**: tampilan, tombol jendela di kanan atau kiri, ikon file, tampilan bawaan, pencarian, ponsel, dan integrasi Windows.

![Pengaturan](../capturas/ajustes.png)

**Semua pintasan keyboard bisa diubah**, dan satu perintah bisa memiliki beberapa pintasan.

![Pintasan keyboard](../capturas/atajos.png)

### Mode gelap

![Mode gelap](../capturas/oscuro.png)

### Dan juga

- **Urungkan dan ulangi** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) untuk salin, pindah, ganti nama, hapus, folder baru, dan arsip.
- **Antrean salin** dengan jeda, kecepatan, dan penanganan konflik.
- **Tab** yang bisa disematkan, diganti nama, dan diurutkan ulang, serta mundur dan maju dengan tombol samping mouse.
- **Jaringan**: komputer di jaringan Anda dan folder berbagi, atau sambungkan ke `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Menu konteks Windows lengkap** (7-Zip, Git, antivirus, "Kirim ke"…) dan seret dan lepas dengan semua aplikasi lain.
- **Integrasi Windows** (opsional): "Buka di Lince" di menu konteks, <kbd>Win</kbd>+<kbd>E</kbd>, dan membuka semua folder dengan Lince Explorer. Hanya mengubah `HKEY_CURRENT_USER` dan bisa dibatalkan dari Pengaturan.
- **Selalu siap**: menutup jendela membuatnya tetap tersembunyi dengan memori yang sangat kecil, jadi bisa terbuka lagi hampir seketika.
- **Pembaca layar** (Narator, NVDA) dapat membaca antarmukanya.

## Seberapa cepat

Diukur di satu PC (Ryzen, SSD NVMe, NVIDIA GT 1030, Windows 11), dibandingkan dengan mesin bawaan Windows.

| Tugas | Lince Explorer | Mesin bawaan Windows |
|---|--:|--:|
| Membuka folder berisi 100.000 file, aplikasi berjalan di latar belakang | **112 ms** | |
| Membuka folder berisi 100.000 file, dari cold start | **179 ms** | |
| Menyalin 10.000 file 4 KB dalam 100 folder | **2,4 s** | 30 s |
| Memindahkan 20.000 file dalam 100 folder ke Recycle Bin | **9–13 ms** | 3,2 s |
| Mencari berdasarkan nama di drive berisi 2,3 juta entri | **24 ms** | |
| Memori saat folder 100.000 file terbuka | **33 MB** | |
| Memori saat tersembunyi di latar belakang | **5–18 MB** | |

<details>
<summary><b>Semua hasil pengukuran, dan cara mengukurnya</b></summary>

#### Membuka folder

Waktu dari aplikasi dijalankan sampai daftar isi folder diam: jendela ditangkap dengan
`PrintWindow` setiap 25 ms dan "siap" adalah perubahan terakhir sebelum 500 ms tanpa perubahan. Median dari tiga kali percobaan setelah pemanasan.
Jendela / siap / memori (angka dari Task Manager). Indeks drive tidak dimuat saat cold start.

| Dari cold start | Lince Explorer |
|---|---|
| Folder kosong | 124 ms / **151 ms** / **21 MB** |
| 1.000 file | 120 ms / **154 ms** / **26 MB** |
| 10.000 file | 123 ms / **162 ms** / **26 MB** |
| 100.000 file | 123 ms / **179 ms** / **33 MB** |

| Aplikasi sudah berjalan di latar belakang | Lince Explorer |
|---|---|
| Folder kosong | 90 ms / **103 ms** / **5 MB** |
| 1.000 file | 94 ms / **107 ms** / **7 MB** |
| 10.000 file | 90 ms / **105 ms** / **8 MB** |
| 100.000 file | 98 ms / **112 ms** / **18 MB** |

#### Menyalin dan menghapus

- 10.000 file 4 KB dalam 100 folder, 8 putaran bergantian, median: Lince Explorer 2,42 s, mesin salin Windows
  (yang dipakai File Explorer) 29–31 s. File kecil disalin 16 sekaligus di SSD, satu per satu di hard disk berputar, dan 4 sekaligus di drive jaringan.
- 20.000 file dalam 100 folder ke Recycle Bin: 9–13 ms, mesin Windows 3,2 s. File dipindahkan ke
  `$Recycle.Bin` milik drive dengan format yang sama seperti yang dipakai Windows, sehingga Recycle Bin di desktop bisa melihat dan memulihkannya.

#### Pencarian

- Berdasarkan nama di seluruh drive D: (2,29 juta entri) dengan indeks: 24 ms. Di bawah satu folder di C:: 8 ms.
- `fecha:hoy` (hari ini) di seluruh PC, dari jurnal perubahan NTFS tiga drive: 4.494 hasil dalam 2 s.
- Membangun indeks langsung dari Master File Table NTFS: 1,57 juta entri di hard disk USB dalam 137 s.

#### Mengapa bisa secepat ini

- Jendela Direct3D 11 miliknya sendiri: frame pertama digambar oleh WARP (renderer CPU Windows, ~10 ms) sementara kartu grafis dinyalakan
  di thread lain, lalu kartu grafis mengambil alih sedetik kemudian tanpa ada yang berubah di layar.
- Ikon dan jenis file di-cache di disk, jadi frame pertama sudah lengkap.
- Isi folder dibaca dengan `GetFileInformationByHandleEx` (100.000 file dalam ~28 ms), dan tidak ada pekerjaan disk yang pernah berjalan di thread jendela.
- Di latar belakang, folder yang Anda buka sudah dibaca selagi jendela masih tersembunyi dan ditampilkan dalam keadaan sudah tergambar.

</details>

## Keyboard

<details>
<summary><b>Tampilkan semua pintasan</b></summary>

Semua pintasan bisa diubah di Pengaturan › Pintasan.

| Tombol | Fungsi |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> atau <kbd>F1</kbd> | Palet perintah |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Lince Mini, dari aplikasi mana pun |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Cari / pencarian lanjutan |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Buka folder |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Tab baru / tutup tab |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Ikon, daftar, kolom, galeri |
| <kbd>Space</kbd> | Quick Look |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Panel ganda / pindah sisi |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Bandingkan / sinkronkan kedua sisi |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Salin / pindahkan ke sisi lain |
| <kbd>F2</kbd> | Ganti nama (jika memilih beberapa: ganti nama massal) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | Recycle Bin / hapus permanen |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Urungkan / ulangi |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Ukuran folder / peta penggunaan disk |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Tampilkan item tersembunyi |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Pengaturan |

</details>

## Instalasi

**Penginstal:** unduh [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (atau
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) untuk Windows on ARM) lalu jalankan. Penginstal ini memasang aplikasi hanya untuk pengguna Anda,
sehingga tidak meminta hak administrator (Anda juga bisa memilih "semua pengguna"), menambahkan Lince Explorer ke menu Start, dan
memungkinkan Anda memilih integrasi dengan Windows: "Open in Lince" di menu klik kanan, Win+E, dan membuka folder secara default.
Hapus instalasinya dari **Pengaturan → Aplikasi** seperti aplikasi lainnya.

**Portabel:** unduh [zip portabel](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), ekstrak di mana saja, lalu buka `lince.exe`.

Membutuhkan Windows 10 atau 11. Pengaturan disimpan di `%APPDATA%\Lince`, sedangkan indeks pencarian dan cache di `%LOCALAPPDATA%\Lince`.

Lince Explorer hanya untuk Windows: aplikasi ini dibangun di atas Direct3D 11, Windows shell, jurnal NTFS dan Master File Table, Media Foundation,
serta Recycle Bin.

<a id="build-from-source"></a>

### Build dari kode sumber

Anda memerlukan [Rust](https://rustup.rs) 1.100 atau yang lebih baru dan Visual Studio C++ build tools (toolchain MSVC Rust menggunakannya untuk linking).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Untuk mem-build penginstal, instal [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 atau yang lebih baru, lalu jalankan
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (hasilnya ada di `dist\`).

Push tag seperti `v0.2.0` akan membuat [GitHub Actions](../../.github/workflows/release.yml) menjalankan pengujian, mem-build x64 dan ARM64, lalu melampirkan
penginstal dan zip portabel ke rilis.

<details>
<summary><b>Struktur proyek</b></summary>

| Folder | Isinya |
|---|---|
| `src/gfx` | Jendela: winit, egui-winit, dan renderer Direct3D 11 |
| `src/app` | Semua yang Anda lihat: tab, tampilan, pratinjau, palet, pengaturan, panel ganda, sinkronisasi, duplikat |
| `src/search` | Indeks drive, jurnal NTFS, dan pencarian dengan menelusuri disk |
| `src/archive` | ZIP, 7z, RAR, tar, dan ISO: menampilkan isi, membaca, mengekstrak, mengedit |
| `src/win` | Semua yang berkomunikasi dengan Windows: daftar file, ikon, menu shell, Recycle Bin, video, PDF, font, 3D |
| `src/core` | Logika murni dengan pengujian: pengurutan alami, kueri, format, perbandingan baris |
| `vendor/egui-winit` | egui-winit dengan perbaikan satu baris agar AltGr bisa mengetik teks |

Detail lebih lanjut (dalam bahasa Spanyol): [fitur](../../docs/FUNCIONES.md), [arsitektur](../../docs/ARQUITECTURA.md), [performa](../../docs/RENDIMIENTO.md).

</details>

## Berkontribusi

Laporan bug, ide, dan pull request sangat diterima: lihat [CONTRIBUTING.md](../../CONTRIBUTING.md). Laporkan masalah keamanan secara pribadi
seperti dijelaskan di [SECURITY.md](../../SECURITY.md).

## Terima kasih

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  dan crate lainnya di `Cargo.toml`.
- Arsip RAR dibaca dengan [rarchive](https://crates.io/crates/rarchive) (MIT), pembaca RAR yang ditulis dengan Rust.
- Ikon jenis berkas berasal dari [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Lisensi

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Nama, logo, dan ikon Lince Explorer ada di `docs/marca/` dan `assets/`.
