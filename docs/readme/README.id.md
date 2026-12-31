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

## Yang baru di 0.1.0

Rilis publik pertama:

- **Pencarian instan** di seluruh drive dengan indeks nama miliknya sendiri, yang selalu diperbarui lewat jurnal perubahan NTFS, ditambah filter (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, ekspresi reguler `re:`) dan pencarian tersimpan.
- **Empat tampilan**: ikon dengan thumbnail, daftar, kolom, dan galeri, lengkap dengan tab, bilah samping, tag warna, serta mode terang atau gelap.
- **Pratinjau** di panel samping dan Quick Look dengan <kbd>Space</kbd>: gambar, video dan audio bersuara, PDF, Word, Excel dan PowerPoint, **kode dengan pewarnaan sintaks**, **font** tanpa perlu menginstalnya, serta **model 3D** (STL dan OBJ) yang berputar mengikuti gerakan mouse.
- **Arsip sebagai folder**: ZIP, 7z, RAR, tar, dan ISO. ZIP, 7z, dan tar bisa diedit langsung di dalamnya; buat ZIP atau 7z dengan kata sandi AES-256.
- **Panel ganda** untuk membandingkan dua folder dan **menyinkronkannya dalam satu langkah** (satu arah, arah sebaliknya, dua arah, atau mirror).
- **Antrean salin** dengan jeda, kecepatan, dan penanganan konflik, serta **urungkan** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) untuk hampir semua tindakan.
- **Pencari file duplikat**, **peta penggunaan disk**, dan **kirim file ke dan dari ponsel** melalui jaringan lokal dengan kode QR.
- **Semua pintasan keyboard bisa diubah**, dan pembaca layar (Narator, NVDA) dapat membaca antarmukanya.

Daftar lengkapnya ada di [CHANGELOG.md](../../CHANGELOG.md).

## Tangkapan layar

| | |
|---|---|
| ![Daftar dengan pratinjau](../../docs/capturas/principal.png) **Daftar** dengan panel pratinjau | ![Ikon dengan thumbnail](../../docs/capturas/iconos.png) **Ikon** dengan thumbnail |
| ![Galeri](../../docs/capturas/galeria.png) **Galeri**: pratinjau besar dan deretan thumbnail | ![Kolom](../../docs/capturas/columnas.png) **Kolom**, seperti Finder |
| ![Mode gelap dengan kode](../../docs/capturas/oscuro-codigo.png) **Mode gelap** dan kode berwarna | ![Quick Look](../../docs/capturas/vista-rapida-codigo.png) **Quick Look** dengan <kbd>Space</kbd> |
| ![Model 3D](../../docs/capturas/modelo-3d.png) **Model 3D** yang berputar dengan mouse | ![Video](../../docs/capturas/video.png) **Video** yang bisa digeser dengan menggerakkan mouse |
| ![Bandingkan](../../docs/capturas/comparar.png) **Panel ganda** membandingkan dua folder | ![Sinkronisasi](../../docs/capturas/sincronizar.png) **Sinkronisasi** dalam satu langkah |
| ![Duplikat](../../docs/capturas/duplicados.png) **Duplikat** berdasarkan nama, ukuran, dan isi | ![Peta disk](../../docs/capturas/mapa.png) **Peta penggunaan disk** |
| ![Palet perintah](../../docs/capturas/paleta.png) **Palet perintah** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Pintasan](../../docs/capturas/atajos.png) **Pintasan yang bisa diatur** |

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

## Apa yang bisa dilakukannya

- **Menjelajah.** Tab yang bisa disematkan, diganti nama, dan diurutkan ulang, mundur dan maju dengan tombol samping mouse, panel ganda, ikon, daftar, kolom,
  dan galeri, panel pratinjau, tag warna, "This PC", Recycle Bin, dan folder berbagi jaringan.
- **Pencarian.** Indeks nama untuk drive Anda (seperti Everything), yang selalu diperbarui lewat jurnal NTFS, dengan filter jenis, ukuran,
  tanggal, path, isi, dan ekspresi reguler, serta pencarian tersimpan di bilah samping.
- **File.** Urungkan dan ulangi, ganti nama massal dengan pratinjau, ukuran folder sesuai permintaan, menu konteks Windows lengkap, seret dan lepas dengan
  semua aplikasi lain, dan antrean salin dengan jeda dan penanganan konflik.
- **Arsip.** ZIP, 7z, RAR, tar, dan ISO terbuka seperti folder; ZIP, 7z, dan tar bisa diedit langsung di dalamnya.
- **Alat.** Bandingkan dan sinkronkan dua folder, cari duplikat, peta penggunaan disk, dan kirim file ke dan dari ponsel lewat Wi-Fi.
- **Windows.** Opsional: "Buka di Lince" di menu konteks, <kbd>Win</kbd>+<kbd>E</kbd>, dan membuka semua folder dengan Lince
  Explorer. Hanya mengubah `HKEY_CURRENT_USER` dan bisa dibatalkan dari Pengaturan.
- **Latar belakang.** Menutup jendela membuatnya tetap tersembunyi dengan memori yang sangat kecil, jadi bisa terbuka lagi hampir seketika.

<details>
<summary><b>Keyboard</b></summary>

Semua pintasan bisa diubah di Pengaturan › Pintasan.

| Tombol | Fungsi |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> atau <kbd>F1</kbd> | Palet perintah (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> dari aplikasi mana pun) |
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
