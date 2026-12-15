# Pedoman UI/UX FluxGet

## Arah Desain
Modern, minimalis, profesional, jelas, dan berorientasi pada aktivitas download.

## Token Warna
- Primary: `#1769E8`
- Secondary: `#101827`
- Accent: `#22D3EE`

Warna status harus memiliki makna konsisten:
- Berjalan: indikator aktif.
- Selesai: indikator sukses.
- Gagal: indikator error.
- Dijeda: indikator netral.
Jangan hanya mengandalkan warna; sertakan teks atau ikon.

## Tipografi
Inter atau Manrope direkomendasikan. Gunakan hierarki heading, body, label, dan metadata yang konsisten.

## Navigasi yang Direncanakan
- Dashboard
- Semua Download
- Sedang Download
- Antrean
- Selesai
- Gagal
- Pengaturan

## Komponen Utama
- Ringkasan statistik.
- Download item/card atau tabel.
- Progress bar.
- Indikator kecepatan.
- Dialog tambah URL.
- Dialog konflik file.
- Filter dan pencarian.
- Toast/notifikasi.
- Empty/loading/error state.

## Interaksi
- Pause, resume, cancel, retry harus memiliki aksi nyata.
- Aksi destruktif memerlukan konfirmasi yang proporsional.
- Berikan feedback ketika aksi sedang diproses.
- Jangan membuat tombol tanpa fungsi.
- Pastikan navigasi keyboard dan fokus terlihat.

## Responsivitas
Prioritaskan desktop Windows, tetapi layout harus tetap dapat menyesuaikan ukuran jendela yang lebih kecil.

## Tema
Dukung dark mode dan light mode jika sesuai dengan stack. Jaga kontras teks dan elemen interaktif.
