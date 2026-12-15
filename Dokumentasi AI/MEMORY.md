# MEMORY — Konteks Berkelanjutan FluxGet

Dokumen ini menyimpan ringkasan konteks proyek agar sesi AI berikutnya dapat melanjutkan pekerjaan tanpa mengulang analisis dari awal.

## Identitas Tetap
- Nama proyek: FluxGet.
- Jenis produk: desktop download manager.
- Tagline: Fast. Smart. Seamless.
- Target awal: Windows Desktop.
- Bahasa komunikasi dan dokumentasi internal: Bahasa Indonesia.
- Bahasa UI default: Inggris.
- Arah visual: modern, minimalis, profesional.
- Warna: `#1769E8`, `#101827`, `#22D3EE`.
- Font rekomendasi: Inter atau Manrope.

## Preferensi Pengembangan
- Gunakan pendekatan Vibe Coding secara iteratif.
- AI diharapkan proaktif dalam pekerjaan berisiko rendah.
- Minta persetujuan untuk perubahan arsitektur besar, tindakan destruktif, publikasi, dan push remote.
- Jangan mengklaim fitur selesai tanpa verifikasi.
- Pertahankan perubahan lokal pengguna.
- Prioritaskan stabilitas, integritas file, keamanan, dan UX.
- Folder Internet Download Manager lokal boleh menjadi referensi umum untuk
  alur dan kategori fitur; implementasi, aset, teks, serta identitas FluxGet
  harus tetap orisinal dan tidak menyalin materi proprietari.

## Keputusan yang Belum Ditetapkan
- Download engine/library.
- Database lokal dan migrasi.
- Kontrak frontend/backend untuk download.
- Sistem packaging dan auto-update.
- Lisensi open-source.
- Logo final.

## Cara Memperbarui Memory
Setelah milestone penting, perbarui dokumen ini dengan:
- Kondisi repository saat ini.
- Stack dan versi yang benar-benar digunakan.
- Fitur yang sudah selesai dan teruji.
- Keputusan teknis yang telah disetujui.
- Masalah yang masih terbuka.
- Lokasi dokumentasi terkait.

Jangan menyimpan rahasia, token, password, atau data pribadi pengguna di file ini.

## Snapshot Terakhir
- Stack desktop yang disetujui: Tauri 2, React/TypeScript/Vite, dan Rust.
- Workspace menggunakan branch lokal `phase1-foundation` dari `origin/main`;
  perubahan aplikasi dan folder `Dokumentasi AI/` masih lokal.
- Fondasi UI FluxGet sudah diimplementasikan; download belum tersedia.
- Frontend lolos `npm test` (3 test), `npm run lint`,
  `npm run check:types`, `npm run format:check`, dan `npm run build`.
- Browser preview desktop serta akses Settings pada viewport sempit sudah
  diperiksa.
- Shell native Windows berhasil dibuild dan proses `FluxGet` berhasil
  diluncurkan lalu ditutup dengan normal. Installer belum dibuat.
- Logging lokal sudah dikonfigurasi, tetapi output native belum dapat
  diverifikasi secara terpisah dari smoke test startup.
- Evaluasi awal: Tokio + reqwest untuk HTTP async; SQLite untuk metadata
  download. Keputusan final ditunda sampai tahap engine/persistensi.
- Mesin pengembangan saat snapshot: Node.js/npm, Rust/Cargo stable MSVC, dan
  Microsoft C++ Build Tools 2022 tersedia.
- Lisensi tetap belum dipilih.
