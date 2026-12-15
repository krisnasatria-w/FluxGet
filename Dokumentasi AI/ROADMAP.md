# ROADMAP — FluxGet

Roadmap ini bersifat rencana. Urutan dan prioritas dapat berubah berdasarkan hasil evaluasi teknis dan feedback pengguna.

## Tahap 0 — Discovery
Tujuan: memahami kondisi repository dan menetapkan fondasi teknis.
- Audit repository.
- Evaluasi Electron dan Tauri.
- Evaluasi bahasa backend dan download engine.
- Rancang arsitektur.
- Tetapkan standar coding dan testing.

**Kriteria selesai:** keputusan arsitektur terdokumentasi dan disetujui.

## Tahap 1 — Fondasi dan UI
Tujuan: menghasilkan aplikasi desktop yang dapat dijalankan dengan kerangka UI konsisten.
- Setup proyek.
- Design system FluxGet.
- Layout dan navigasi.
- Dashboard awal.
- Pengaturan tema.
- Infrastruktur logging dan error reporting lokal.

**Kriteria selesai:** aplikasi dapat dijalankan dan navigasi utama berfungsi.

## Tahap 2 — Download HTTP/HTTPS Dasar
Tujuan: mengunduh file dengan andal menggunakan satu koneksi.
- Tambah URL.
- Validasi URL.
- Progress dan kecepatan.
- Pause/resume/cancel.
- Penanganan error.
- Penyimpanan state.

**Kriteria selesai:** skenario download normal dan kegagalan utama berhasil diuji.

## Tahap 3 — Manajemen Download
Tujuan: mengelola banyak tugas.
- Queue FIFO selama sesi aplikasi. **Selesai:** URL dan path queued task tidak
  disimpan di disk.
- Batas concurrent downloads yang dapat diatur antara 1–10 (default 3).
  **Selesai.**
- Riwayat.
- Pencarian/filter.
- Kategori.
- Pengaturan lokasi file.

**Kriteria selesai:** tugas dapat dikelola dan dipulihkan sesuai perilaku yang
didokumentasikan. Antrean sementara tidak bertahan setelah aplikasi ditutup;
riwayat final tetap disimpan.

## Tahap 4 — Multi-Connection
Tujuan: meningkatkan kemampuan download jika server mendukung.
- Deteksi HTTP Range.
- Segmentasi.
- Pengunduhan segmen paralel.
- Validasi konsistensi resource.
- Penggabungan segmen.
- Fallback satu koneksi.

**Kriteria selesai:** pengujian server yang mendukung dan tidak mendukung Range berjalan benar, dan hasil file tervalidasi.

## Tahap 5 — Fitur Lanjutan
- Scheduler.
- Bandwidth limiter.
- Retry policy.
- Clipboard monitoring opsional.
- Notifikasi.
- Evaluasi integrasi browser.

**Kriteria selesai:** fitur memiliki pengaturan, dokumentasi, dan test relevan.

## Tahap 6 — Stabilitas dan Rilis
- Audit keamanan.
- Uji performa dan penggunaan resource.
- Uji instalasi/uninstall.
- Uji upgrade.
- Perbaikan bug.
- Dokumentasi pengguna.
- Packaging dan release.

**Kriteria selesai:** build rilis dapat dipasang dan skenario utama lolos pengujian.

## Prinsip Prioritas
Integritas file dan keandalan lebih penting daripada mengejar angka kecepatan. Jangan memulai fitur lanjutan sebelum fondasi yang dibutuhkannya stabil.
