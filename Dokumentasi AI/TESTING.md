# TESTING — Strategi Pengujian FluxGet

## Tujuan
Memastikan aplikasi dan download engine berfungsi, aman, dan stabil. Pengujian harus dapat diulang dan hasilnya dicatat.

## Jenis Pengujian
1. Unit test: fungsi dan logika kecil.
2. Integration test: interaksi download engine, database, dan sistem file.
3. UI test: alur interaksi utama.
4. Regression test: memastikan perubahan tidak merusak fitur lama.
5. Build/package test: memastikan aplikasi dapat dibangun dan dipasang.

## Skenario Download Dasar
- URL HTTP valid.
- URL HTTPS valid.
- URL tidak valid.
- DNS gagal.
- Timeout.
- Server mengembalikan 404/403/500.
- Server menutup koneksi di tengah transfer.
- File berukuran kecil dan besar.
- Nama file mengandung karakter khusus.
- File tujuan sudah ada.
- Ruang disk tidak cukup.
- Pengguna membatalkan download.
- Aplikasi ditutup saat download berlangsung.

## Pause dan Resume
- Pause saat transfer berjalan.
- Resume setelah pause.
- Resume setelah aplikasi dimulai ulang.
- Resume ketika server mendukung Range.
- Fallback atau pesan yang tepat ketika server tidak mendukung Range.
- Resource berubah sejak download parsial dibuat.
- File parsial rusak atau metadata hilang.

## Multi-Connection
- Server mendukung Range dan memberikan Content-Range benar.
- Server mengabaikan Range.
- Server memberikan Content-Range tidak sesuai.
- ETag atau Last-Modified berubah.
- Salah satu segmen gagal.
- Beberapa segmen selesai pada waktu berbeda.
- Pembatalan saat beberapa segmen aktif.
- Hasil akhir dibandingkan dengan checksum sumber uji.

## Queue dan Persistensi
- Menambahkan beberapa tugas dan memastikan urutan FIFO.
- Batas concurrency 1–10; default tiga transfer.
- Menurunkan batas tidak menghentikan transfer yang sudah aktif.
- Membatalkan tugas queued tanpa memulai request jaringan.
- Memastikan antrean sesi tidak dipulihkan setelah restart karena URL/path
  queued tidak disimpan.
- Memastikan transfer aktif ditandai interrupted setelah restart.
- Menghindari duplikasi tugas yang tidak disengaja.

## UI
- Navigasi utama.
- Empty state.
- Loading state.
- Error state.
- Tema gelap/terang.
- Resize jendela.
- Tombol pause/resume/cancel.
- Pencarian dan filter.
- Aksesibilitas dasar dan fokus keyboard.

## Kriteria Kelulusan
- Tidak ada error kritis.
- Hasil file sesuai sumber uji.
- State download konsisten.
- UI tidak freeze.
- Error ditampilkan dengan jelas.
- Test yang relevan lulus.

## Catatan Hasil
Setiap laporan pengujian harus menyebutkan:
- Tanggal/waktu.
- Versi atau commit.
- Lingkungan pengujian.
- Perintah/test yang dijalankan.
- Hasil aktual.
- Kegagalan dan tindak lanjut.

Jangan mencatat test sebagai lulus jika belum dijalankan.
