# Changelog FluxGet

Semua perubahan penting proyek dicatat di sini.

Format mengikuti prinsip Keep a Changelog. Versi menggunakan Semantic Versioning ketika skema versi sudah ditetapkan.

## [Belum dirilis]

### Ditambahkan
- Dokumen awal proyek dan pedoman AI coding.
- Rencana produk, roadmap, dan strategi testing.
- Fondasi UI Tauri/React dengan navigasi dan tema gelap/terang.
- Ikon aplikasi desktop dihasilkan dari mark brand FluxGet.
- Integrasi logging lokal untuk proses desktop.
- Konfigurasi lint, format, type-check, dan Vitest; tiga test UI.
- Preview responsif dengan akses Settings yang tersedia pada viewport sempit.
- Build dan smoke test peluncuran shell native Windows.
- Riwayat download lokal menggunakan SQLite, dengan migrasi berversi dan
  pemulihan status tugas terputus.
- Antrean FIFO sesi aplikasi, pembatalan tugas yang masih menunggu, dan batas
  concurrency yang dapat diatur dari Settings.

### Diubah
- Stack desktop disetujui: Tauri 2, React/TypeScript/Vite, dan Rust.

### Diperbaiki
- Belum ada.

### Diketahui
- Transfer parsial tidak dipulihkan setelah aplikasi ditutup; status tugas
  non-terminal ditandai terputus saat startup.
- Antrean yang belum dimulai tidak disimpan dan hilang saat FluxGet ditutup.
- Installer Windows belum dibuat; packaging masih berada pada milestone rilis.
- Lisensi proyek belum ditetapkan.
