# Rancangan Arsitektur FluxGet

## Status
Tauri 2, React/TypeScript, dan Rust disetujui sebagai fondasi desktop. Tokio +
`reqwest` disetujui untuk transfer HTTP/HTTPS satu koneksi. SQLite melalui
`rusqlite` digunakan untuk metadata riwayat download.

## Stack Fondasi yang Disetujui

- Tauri 2 sebagai desktop shell dan batas IPC.
- React, TypeScript, dan Vite sebagai UI.
- Rust sebagai application core.

Tokio + `reqwest` adalah transport HTTP async untuk slice pertama Tahap 2.
Database SQLite menyimpan metadata riwayat lokal, tetapi belum mendukung
pemulihan transfer parsial setelah restart.

## Prinsip
- Pisahkan presentasi, domain, layanan, dan persistence.
- Download engine tidak boleh bergantung pada komponen UI.
- UI berkomunikasi dengan backend melalui batas API yang terdefinisi.
- Operasi panjang berjalan di worker/task terpisah.
- State penting dapat dipulihkan setelah aplikasi dimulai ulang.
- Komponen penting dapat diuji tanpa menjalankan seluruh aplikasi.

## Modul Konseptual

### Presentation
Tanggung jawab:
- Navigasi dan halaman.
- Komponen daftar download.
- Detail dan progress.
- Pengaturan pengguna.
- Status loading, error, dan empty.

### Application
Tanggung jawab:
- Use case tambah download.
- Pause/resume/cancel.
- Pengelolaan antrean.
- Penjadwalan.
- Koordinasi layanan dan penyimpanan.

### Domain
Tanggung jawab:
- Model DownloadTask.
- Status dan transisi download.
- Aturan antrean.
- Kebijakan retry.
- Validasi state.

### Download Engine
Tanggung jawab:
- HTTP client.
- Streaming ke disk.
- Range/segment manager.
- Progress aggregation.
- Retry, timeout, dan cancellation.
- Validasi resource dan file.

### Persistence
Tanggung jawab:
- Metadata download.
- Pengaturan.
- Riwayat.
- Migrasi skema.

### Platform Integration
Tanggung jawab:
- Dialog file.
- Notifikasi.
- Clipboard opsional.
- Integrasi browser pada fase lanjutan.

## Batas Komunikasi

UI mengirim aksi melalui Tauri commands bertipe dan menerima pembaruan status
melalui Tauri events. `start_download`, `pause_download`, `resume_download`,
`cancel_download`, dan `set_download_limit` mengendalikan transfer satu
koneksi; event
`download://update` menyampaikan status dan progress tanpa mengirim path lokal
penuh ke UI. Operasi jaringan dan file berjalan pada core Rust, bukan pada UI
thread. Capability dan command yang diekspos harus dibatasi sesuai fitur yang
benar-benar digunakan.

Pause/resume berlaku selama sesi aplikasi. Resume melanjutkan file parsial
hanya setelah respons HTTP Range dan validator sumber cocok; jika tidak, file
parsial dikosongkan dan transfer dimulai ulang. Metadata riwayat download
disimpan di SQLite dalam direktori data aplikasi melalui `rusqlite`; operasi
database dijalankan pada blocking pool. Skema dikelola dengan migrasi SQL
berversi. Database menyimpan ID, nama file, status, progress akhir, kecepatan
akhir, dan pesan error, tetapi tidak menyimpan URL penuh atau path tujuan. Pada
startup, status downloading, paused, atau retrying dari sesi sebelumnya diubah
menjadi failed/interrupted. Transfer parsial tidak dilanjutkan setelah restart;
progress aktif juga tidak ditulis berkala.

Scheduler mengelola antrean FIFO di memori. URL dan path tujuan hanya disimpan
selama sesi aplikasi dan tidak disimpan ke SQLite; entri yang masih menunggu
hilang saat aplikasi ditutup. Batas concurrency default adalah tiga transfer
dan dapat diatur antara satu sampai sepuluh dari Settings. Mengurangi batas
tidak menghentikan transfer aktif; batas baru berlaku saat scheduler memilih
tugas berikutnya.

UI memuat history dengan command `list_downloads` setelah memasang listener
`download://update`. Hasil pemuatan digabungkan dengan state yang sudah ada,
agar pemuatan asynchronous tidak menimpa event transfer yang lebih baru.

Retry otomatis dibatasi tiga kali setelah percobaan awal dengan backoff 250,
500, dan 1000 ms. Hanya gangguan jaringan, timeout, body terputus, HTTP 408,
429, dan 5xx yang dicoba ulang; setiap retry memulai file sementara dari byte 0.

## Model Status Konseptual
- queued
- preparing
- downloading
- paused
- completed
- failed
- cancelled
- verifying

Transisi status harus divalidasi agar state tidak saling bertentangan.

## Alur Tambah Download
1. Pengguna memasukkan URL.
2. Aplikasi memvalidasi skema dan input.
3. Backend mengambil metadata awal jika diperlukan.
4. Pengguna mengonfirmasi nama dan lokasi file.
5. Tugas masuk ke antrean FIFO di memori.
6. Scheduler menjalankan tugas sesuai batas concurrency; metadata awal dan
   status akhir disimpan ke SQLite tanpa URL/path.
7. Engine mengirim progress dan status.
8. File diverifikasi dan difinalisasi.
9. Status akhir disimpan dan UI diperbarui.

## Catatan
Engine HTTP dimulai dengan satu koneksi. Multi-connection hanya ditambahkan
setelah deteksi dan validasi HTTP Range, ukuran, serta validator resource.
Settings native, antrean yang tahan restart, dan pemulihan transfer parsial
belum diimplementasikan.
