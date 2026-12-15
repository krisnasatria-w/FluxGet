# TASKS — Daftar Pekerjaan FluxGet

Perbarui daftar ini setiap kali pekerjaan dimulai atau selesai. Jangan mengubah status menjadi selesai sebelum verifikasi.

Legenda:
- [ ] Belum dikerjakan
- [x] Selesai dan diverifikasi
- [~] Sedang dikerjakan
- [!] Terhambat

## Prioritas 0 — Audit dan Persiapan
- [x] Audit struktur repository dan status Git.
- [x] Tinjau dokumentasi proyek.
- [x] Evaluasi pilihan framework desktop.
- [x] Evaluasi pilihan download engine.
- [x] Usulkan arsitektur dan dependency utama.
- [x] Minta persetujuan untuk keputusan arsitektur besar.
- [ ] Tetapkan lisensi proyek.

## Prioritas 1 — Fondasi Aplikasi
- [x] Siapkan struktur proyek.
- [x] Siapkan formatter, linter, dan test runner.
- [x] Implementasikan shell/layout aplikasi.
- [x] Implementasikan navigasi utama.
- [x] Implementasikan design tokens dan komponen dasar.
- [x] Implementasikan tema gelap/terang.
- [x] Verifikasi type-check, lint, format, test, dan production build frontend.
- [ ] Siapkan penyimpanan konfigurasi native.
- [x] Build dan verifikasi shell desktop native Windows.

## Prioritas 2 — Download Dasar
- [x] Tambah download satu koneksi melalui URL HTTP/HTTPS.
- [x] Tampilkan progres, ukuran, dan kecepatan.
- [x] Implementasikan pause/resume aman selama sesi aplikasi.
- [x] Implementasikan cancel.
- [x] Tangani nama file dan konflik file tanpa menimpa file.
- [x] Tampilkan kegagalan jaringan, timeout, dan status HTTP error.
- [x] Implementasikan retry otomatis dengan batas percobaan dan backoff.
- [x] Simpan dan pulihkan riwayat/status download tanpa URL atau path penuh;
  tandai transfer non-terminal sebagai terputus saat aplikasi dimulai ulang.

## Prioritas 3 — Manajemen Download
- [x] Antrean FIFO selama sesi aplikasi; URL dan path tujuan tidak disimpan
  ke database.
- [x] Batas unduhan bersamaan yang dapat diatur (1–10; default 3).
- [x] Riwayat download lokal dasar.
- [ ] Filter dan pencarian.
- [ ] Kategori file.
- [ ] Buka folder hasil download.

## Prioritas 4 — Download Lanjutan
- [ ] Deteksi dukungan HTTP Range.
- [ ] Multi-connection download.
- [ ] Validasi ETag/Last-Modified atau validator yang sesuai.
- [ ] Pemulihan segmen setelah aplikasi berhenti.
- [ ] Bandwidth limiter.
- [ ] Scheduler.

## Prioritas 5 — Integrasi dan Rilis
- [ ] Clipboard monitoring opsional.
- [ ] Evaluasi browser integration.
- [ ] Notifikasi desktop.
- [ ] Installer Windows.
- [ ] Pengujian instalasi dan upgrade.
- [ ] Dokumentasi pengguna.
- [ ] Persiapan release pertama.

## Pekerjaan Aktif

- Fondasi UI Tauri/React dan download HTTP/HTTPS satu koneksi sudah
  terimplementasi.
- Test frontend, lint, type-check, format, dan production build lulus; sebelas
  test frontend dan tujuh belas test Rust lulus.
- Preferensi tema dan batas concurrency memakai WebView local storage; backend
  settings native belum dibuat.
- Build native Windows tanpa installer berhasil.
- Metadata riwayat disimpan di SQLite lokal; URL penuh dan path tujuan tidak
  disimpan. Transfer non-terminal ditandai terputus pada startup dan tidak
  dilanjutkan otomatis.
- Antrean berjalan FIFO selama sesi aplikasi; URL dan path tetap di memori,
  sehingga entri antrean yang belum mulai hilang saat aplikasi ditutup.
- Maksimum transfer aktif dapat diatur dari Settings antara 1–10 (default 3);
  penurunan limit tidak menghentikan transfer yang sudah berjalan.
- Persistence menyimpan awal dan hasil akhir transfer; progress berjalan tidak
  ditulis terus-menerus ke database.
- Pause/resume berfungsi selama sesi aplikasi; HTTP Range dan validator
  digunakan bila cocok, selain itu transfer dimulai ulang dari byte 0.
- Retry otomatis menangani gangguan jaringan, timeout, HTTP 408, 429, dan 5xx;
  maksimal tiga retry dengan backoff 250/500/1000 ms, dan setiap retry dimulai
  ulang dari byte 0.

## Hambatan

Tidak ada hambatan aktif. Installer Windows, penyimpanan settings native,
pemulihan transfer parsial, dan fitur manajemen lanjutan belum dikerjakan
sesuai urutan roadmap.
