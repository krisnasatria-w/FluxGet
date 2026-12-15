# PROJECT HANDOFF — FluxGet

## 1. Ringkasan

**Nama:** FluxGet  
**Jenis:** Aplikasi download manager desktop  
**Tagline:** Fast. Smart. Seamless.  
**Target awal:** Windows Desktop  
**Target jangka panjang:** Arsitektur yang memungkinkan dukungan platform lain jika layak.

FluxGet adalah download manager modern yang terinspirasi oleh kebutuhan pengguna aplikasi seperti Internet Download Manager, tetapi harus memiliki identitas, implementasi, dan pengalaman produk sendiri.

## 2. Visi Produk

Membuat aplikasi untuk mengelola unduhan dengan cepat, andal, mudah digunakan, dan transparan terhadap status proses download.

Tujuan kualitas:
- Stabil saat jaringan tidak konsisten.
- Menjaga integritas file.
- Mengelola banyak tugas secara teratur.
- UI modern dan mudah dipahami.
- Penggunaan CPU dan RAM yang wajar.
- Mudah dipelihara dan dikembangkan.

## 3. Identitas Brand

- Nama: FluxGet
- Tagline: Fast. Smart. Seamless.
- Primary: `#1769E8`
- Secondary: `#101827`
- Accent: `#22D3EE`
- Font rekomendasi: Inter atau Manrope
- Arah visual: modern, minimalis, profesional.

Konsep logo: simbol huruf F atau bentuk aliran/panah download. Logo final belum ditetapkan.

## 4. Pengguna dan Skenario Utama

Pengguna desktop yang sering mengunduh file dan membutuhkan:
- Menambahkan URL download.
- Melihat progres dan kecepatan.
- Pause, resume, dan membatalkan tugas.
- Mengatur antrean.
- Menemukan file hasil download.
- Memulihkan unduhan setelah aplikasi atau koneksi terhenti.

## 5. Fitur yang Direncanakan

### Fondasi
- Menambahkan URL.
- Download HTTP/HTTPS.
- Progress, kecepatan, ukuran, dan estimasi waktu jika datanya memadai.
- Pause/resume/cancel.
- Lokasi penyimpanan.
- Penanganan nama file dan konflik file.

### Manajemen
- Daftar semua download.
- Status aktif, antrean, selesai, dan gagal.
- Riwayat.
- Pencarian dan filter.
- Antrean FIFO selama sesi aplikasi dan batas concurrent 1–10 (default 3);
  URL/path queued tidak dipersistenkan.
- Retry dan penjadwalan.

### Engine Lanjutan
- Multi-connection dengan HTTP Range.
- Validasi segmen dan resource.
- Pemulihan download setelah aplikasi ditutup.
- Bandwidth limiter.

### Integrasi Lanjutan
- Clipboard monitoring yang dapat diaktifkan/nonaktifkan.
- Browser extension atau integrasi browser.
- Notifikasi sistem.

Daftar ini adalah target produk; status implementasi terkini dicatat di
`TASKS.md` dan README.

## 6. Rancangan Navigasi

- Dashboard
- Semua Download
- Sedang Download
- Antrean
- Selesai
- Gagal
- Pengaturan

Navigasi final dapat disesuaikan setelah prototipe dan pengujian usability.

## 7. Persyaratan Nonfungsional

- UI tidak boleh freeze selama download berjalan.
- Operasi file harus aman.
- Status tugas harus konsisten.
- Error harus ditampilkan dengan pesan yang dapat dipahami.
- Pengaturan dan riwayat harus bertahan setelah aplikasi ditutup jika sudah diimplementasikan.
- Aplikasi tidak boleh menjalankan file hasil download secara otomatis.
- Tidak boleh ada pengumpulan data tersembunyi.

## 8. Teknologi

Stack belum ditetapkan. AI harus mengevaluasi Electron, Tauri, bahasa backend, download library, database lokal, packaging, dan kemudahan testing. Catat keputusan di `KEPUTUSAN.md`.

## 9. Batasan Produk

- Fokus awal pada HTTP/HTTPS.
- Jangan mengasumsikan semua server mendukung Range Requests.
- Jangan menjanjikan peningkatan kecepatan pada semua kondisi.
- Dukungan protokol lain, torrent, streaming capture, atau fitur sejenis tidak termasuk ruang lingkup awal kecuali diminta secara eksplisit.

## 10. Definisi Selesai

Fitur dapat disebut selesai jika:
1. Kode sudah diimplementasikan.
2. Aplikasi berhasil dijalankan atau build terkait berhasil.
3. Pengujian relevan dijalankan.
4. Error utama ditangani.
5. Tidak ada regresi yang diketahui pada alur terkait.
6. Dokumentasi dan status tugas diperbarui.

## 11. Instruksi Awal

Audit repository yang ada, evaluasi teknologi, susun arsitektur dan milestone. Jangan melakukan perubahan arsitektur besar sebelum mendapat persetujuan pengguna.
