# RULES — Standar Pengembangan FluxGet

## 1. Struktur dan Arsitektur
- Pisahkan UI, domain/business logic, layanan, persistence, dan integrasi sistem.
- Hindari ketergantungan silang yang tidak perlu.
- Gunakan interface/abstraksi bila membantu pengujian dan penggantian implementasi.
- Jangan membuat abstraksi berlebihan untuk kebutuhan sederhana.

## 2. Kualitas Kode
- Gunakan nama identifier yang jelas dalam Bahasa Inggris.
- Buat fungsi dan modul dengan tanggung jawab terfokus.
- Hindari duplikasi.
- Tangani error secara eksplisit.
- Hapus kode mati dan dependency yang tidak digunakan.
- Ikuti formatter dan linter yang dipilih proyek.

## 3. UI/UX
- Ikuti warna brand: `#1769E8`, `#101827`, `#22D3EE`.
- Gunakan tipografi dan spacing konsisten.
- Pastikan loading, empty, error, dan success states tersedia.
- Semua tombol dan menu harus memiliki perilaku nyata.
- Jangan gunakan data contoh sebagai data produksi tanpa label.
- Pastikan UI tetap responsif saat download berjalan.
- Hormati preferensi tema dan aksesibilitas.

## 4. Download
- Streaming file ke disk; hindari memuat seluruh file besar ke RAM.
- Validasi URL dan respons server.
- Gunakan timeout dan cancellation.
- Validasi Range dan Content-Range sebelum memproses segmen.
- Jangan resume ke resource yang berubah tanpa validasi.
- Tangani nama file tidak valid dan konflik file.
- Gunakan file sementara dan finalisasi secara aman.
- Jangan menjalankan file yang diunduh secara otomatis.

## 5. Keamanan
- Jangan menyimpan rahasia di repository.
- Validasi path dan cegah path traversal.
- Jangan percaya nama file atau header dari server.
- Batasi redirect dan tangani skema URL secara aman.
- Hindari menjalankan perintah shell dari input pengguna.
- Periksa lisensi dan reputasi dependency.

## 6. Performa
- Hindari pekerjaan berat pada UI thread.
- Batasi concurrency dengan konfigurasi yang masuk akal.
- Hindari polling terlalu sering.
- Perbarui UI dengan frekuensi yang wajar.
- Ukur sebelum melakukan optimasi kompleks.

## 7. Pengujian
- Tambahkan test untuk logika penting.
- Gunakan mock server atau fixture untuk skenario HTTP.
- Uji error path dan pembatalan.
- Uji regresi setelah perubahan.
- Jangan menghapus test hanya untuk membuat pipeline lolos.

## 8. Dokumentasi
- Perbarui dokumentasi jika perilaku, konfigurasi, atau arsitektur berubah.
- Tandai fitur berdasarkan status aktual.
- Catat keputusan penting di `KEPUTUSAN.md`.
