# KEPUTUSAN TEKNIS — FluxGet

Catat keputusan teknis yang berdampak pada arsitektur, dependency, keamanan, atau kompatibilitas.

Gunakan format:
- ID
- Tanggal
- Status: Diusulkan / Disetujui / Ditolak / Digantikan
- Konteks
- Pilihan yang dipertimbangkan
- Keputusan
- Alasan
- Konsekuensi

---

## ADR-001 — Framework Desktop dan Bahasa UI/Backend

**Status:** Disetujui — 2026-12-15

**Konteks:** FluxGet ditargetkan sebagai aplikasi desktop dengan kebutuhan UI modern, download engine yang stabil, penggunaan resource yang wajar, dan packaging Windows.

**Pilihan yang dievaluasi:**
- Electron dengan UI/backend TypeScript.
- Tauri 2 dengan UI web dan core Rust.

**Keputusan:**
- Tauri 2 untuk desktop shell.
- React, TypeScript, dan Vite untuk UI.
- Rust untuk application core dan download engine.

**Alasan:**
Target awal Windows membutuhkan core native yang bisa menjalankan operasi
jaringan dan file tanpa memblokir UI. Tauri memakai WebView sistem dan
menyediakan batas IPC yang dapat dibatasi. Electron tetap menjadi alternatif
jika konsistensi Chromium atau kebutuhan ekosistem kemudian lebih penting
daripada ukuran/runtime yang dibundel.

**Konsekuensi:**
Pengembangan desktop memerlukan Rust, Microsoft C++ Build Tools, dan
prasyarat WebView2 di Windows. Rust memiliki kurva belajar lebih tinggi.
Pengguna akhir tidak perlu memasang Rust; installer rilis harus memastikan
WebView2 tersedia. Dukungan platform selain Windows tetap dievaluasi.

---

## ADR-002 — Download Engine

**Status:** Disetujui — 2026-12-15

**Konteks:** Download engine harus mendukung HTTP/HTTPS, pembatalan, pause/resume, retry, dan kemungkinan multi-connection.

**Kriteria evaluasi:**
- Dukungan streaming ke disk.
- HTTP Range.
- Kontrol koneksi dan timeout.
- Stabilitas saat koneksi terputus.
- Validasi respons.
- Lisensi dependency.
- Kemudahan testing.

**Pilihan yang dipertimbangkan:**
- Tokio + `reqwest`: client async tingkat tinggi, streaming, timeout, TLS, dan
  dukungan koneksi sistem.
- `hyper`: kontrol HTTP lebih rendah dengan lebih banyak kode integrasi.
- `ureq`: API blocking sederhana, tetapi kurang sesuai untuk operasi async yang
  harus tetap responsif saat UI berjalan.

**Keputusan:**
- Gunakan Tokio + `reqwest` dengan TLS berbasis Rustls.
- Mulai dari satu koneksi HTTP/HTTPS, streaming ke file sementara, progress,
  dan cancellation.
- Gunakan dialog native untuk pemilihan lokasi dan finalisasi tanpa menimpa
  file yang sudah ada.
- Pada slice awal, tunda pause/resume, retry otomatis, history, database, HTTP
  Range, dan multi-connection. Pause/resume kemudian ditetapkan pada ADR-005;
  range untuk multi-connection tetap ditunda.

**Alasan:** Kombinasi ini menyediakan API async dan streaming yang mapan tanpa
membangun ulang protokol HTTP. Operasi jaringan dan file berjalan di luar UI.

**Konsekuensi:** `reqwest`, Tokio, dan dukungan cancellation menambah dependency.
Belum ada pemulihan setelah aplikasi ditutup; file sementara dibersihkan saat
task dibatalkan atau gagal. URL tidak dicatat ke log.

---

## ADR-003 — Database Lokal

**Status:** Disetujui — 2026-12-15

**Konteks:** Aplikasi mungkin perlu menyimpan metadata tugas, antrean, pengaturan, dan riwayat.

**Kriteria evaluasi:**
- Transaksi dan konsistensi.
- Kemudahan migrasi skema.
- Kinerja.
- Backup dan pemulihan.
- Kompatibilitas framework.

**Pilihan yang dipertimbangkan:**
- SQLite dengan `rusqlite`, operasi dijalankan melalui blocking pool Tauri.
- SQLite dengan SQLx dan akses async.

**Keputusan:**
- Gunakan SQLite melalui `rusqlite` untuk metadata riwayat download.
- Simpan database di direktori data aplikasi dan kelola skema dengan migrasi
  SQL berversi.
- Jangan simpan URL penuh, path tujuan, atau path file sementara.
- Saat startup, tandai tugas berstatus downloading, paused, atau retrying dari
  sesi sebelumnya sebagai failed/interrupted. Jangan mencoba melanjutkan
  transfer parsial.

**Alasan:** Data lokal saat ini sederhana dan operasi tulis/baca jarang.
`rusqlite` memberi API SQLite langsung tanpa runtime async database terpisah;
operasi koneksi dipindahkan ke blocking pool agar tidak menghambat UI.

**Konsekuensi:** Riwayat lintas sesi tersedia, tetapi resume setelah restart,
antrean yang bertahan setelah restart, dan penyimpanan progress berkala belum
tersedia. Error dan nama file
ditampilkan/disimpan sesuai metadata status; URL penuh dan path tujuan tidak
disimpan.

---

## ADR-004 — Lisensi Proyek

**Status:** Belum diputuskan

**Konteks:** Repository GitHub belum memiliki lisensi yang ditetapkan.

**Catatan:** Jangan mengasumsikan proyek otomatis berlisensi MIT atau open-source hanya karena repository bersifat publik.

**Keputusan:** Pemilik proyek harus menentukan lisensi sebelum publikasi distribusi.

---

## ADR-005 — Pause/Resume Aman untuk Transfer Satu Koneksi

**Status:** Disetujui — 2026-12-15

**Konteks:** Transfer satu koneksi perlu dapat dijeda dan dilanjutkan tanpa
menggabungkan bagian file yang berasal dari versi sumber yang berbeda.

**Pilihan yang dipertimbangkan:**
- Menyimpan status dan file parsial agar dapat dipulihkan setelah aplikasi
  ditutup.
- Menjeda transfer hanya selama sesi aplikasi dan menyimpan bagian parsial
  sementara.
- Selalu memulai ulang transfer setelah dilanjutkan.

**Keputusan:**
- Pause/resume berlaku selama aplikasi berjalan; pemulihan setelah restart
  menunggu desain persistence.
- Saat resume, kirim HTTP Range dan If-Range dengan ETag kuat atau
  Last-Modified yang tersedia, lalu validasi Content-Range sebelum menambahkan
  data ke file parsial.
- Jika validator tidak ada, server mengabaikan Range, atau respons range tidak
  konsisten, mulai ulang dari byte 0 dengan mengosongkan file parsial.
- Tetap gunakan file sementara di folder tujuan dan finalisasi tanpa menimpa
  file yang ada.

**Alasan:** Melanjutkan hanya pada offset yang tervalidasi mencegah file rusak
ketika konten sumber berubah atau server tidak benar-benar mendukung resume.
Fallback mengutamakan integritas file di atas penghematan bandwidth.

**Konsekuensi:** Resume dapat mengunduh ulang dari awal pada server tertentu.
Transfer yang dijeda tidak bertahan setelah aplikasi ditutup. Kebijakan ini
tidak mengaktifkan multi-connection.

---

## ADR-006 — Retry Otomatis Terbatas

**Status:** Disetujui — 2026-12-15

**Konteks:** Transfer dapat gagal karena gangguan jaringan atau respons server
sementara, tetapi retry tanpa batas dapat membebani jaringan dan membuat tugas
macet.

**Keputusan:**
- Maksimal tiga retry setelah percobaan awal.
- Gunakan backoff 250 ms, 500 ms, lalu 1000 ms.
- Retry untuk timeout/kegagalan koneksi, body terputus, respons HTTP 408, 429,
  dan 5xx.
- Jangan retry error file lokal atau error HTTP non-transien.
- Setiap percobaan ulang dimulai dari byte 0 agar data dari respons berbeda
  tidak tercampur; UI menampilkan status `retrying`.

**Alasan:** Batas percobaan dan jeda singkat membatasi beban serta waktu tunggu,
sementara memulai ulang menjaga integritas file tanpa mengandalkan validator
yang mungkin berubah selama percobaan gagal.

**Konsekuensi:** Retry dapat mengunduh ulang data yang sudah diterima sebelum
gangguan. Status dan jumlah percobaan belum dipersistenkan.

---

## ADR-007 — Antrean Sesi dan Batas Concurrency

**Status:** Disetujui — 2026-12-15

**Konteks:** Pengelolaan banyak tugas memerlukan antrean dan batas transfer
bersamaan. URL dan path tujuan merupakan data sensitif dan sebelumnya diputuskan
untuk tidak disimpan di database lokal.

**Pilihan yang dipertimbangkan:**
- Menyimpan seluruh URL dan path agar antrean dapat dipulihkan saat restart.
- Menjaga antrean di memori selama aplikasi berjalan.

**Keputusan:**
- Gunakan antrean FIFO selama sesi aplikasi; pengguna dapat membatalkan tugas
  yang masih menunggu.
- Jangan menyimpan URL atau path tujuan untuk tugas yang masih di antrean.
- Gunakan batas concurrency default 3, dapat diatur dari 1 sampai 10 melalui
  Settings.
- Saat batas diturunkan, jangan menghentikan transfer yang sudah aktif; batas
  baru mengatur pemilihan tugas berikutnya.

**Alasan:** Kebijakan ini menghadirkan antrean dan kontrol beban tanpa
memperluas data pribadi yang disimpan di disk. Tiga transfer adalah default
moderat; rentang pengaturan memberi pengguna kontrol atas penggunaan jaringan
dan resource.

**Konsekuensi:** Antrean yang belum dimulai hilang saat FluxGet ditutup.
Transfer aktif tetap muncul di riwayat sebagai terputus pada startup, tetapi
tidak dilanjutkan otomatis.
