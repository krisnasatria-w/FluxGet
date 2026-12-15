# Spesifikasi Download Engine FluxGet

## Ruang Lingkup Awal
HTTP dan HTTPS. Protokol lain tidak termasuk kecuali diputuskan kemudian.

## Download Satu Koneksi
- Validasi URL.
- Tangani redirect dengan kebijakan aman.
- Periksa status HTTP.
- Streaming data ke file, bukan menampung seluruh file di RAM.
- Tampilkan progress jika ukuran diketahui.
- Jika ukuran tidak diketahui, tampilkan indikator yang sesuai.
- Dukung timeout dan cancellation.
- Tangani ruang disk habis dan error filesystem.

## Pause dan Resume
Resume tidak boleh sekadar melanjutkan penulisan byte tanpa memvalidasi resource.
- Simpan metadata resource.
- Gunakan Range saat server mendukung.
- Validasi respons 206 dan Content-Range.
- Periksa validator resource seperti ETag atau Last-Modified jika tersedia.
- Jika resource berubah atau validasi gagal, mulai ulang atau minta keputusan pengguna.

## Multi-Connection
Multi-connection hanya boleh aktif jika:
- Server mengiklankan atau terbukti mendukung byte ranges.
- Respons segmen sesuai dengan rentang yang diminta.
- Ukuran total konsisten.
- Resource tidak berubah selama transfer.

Tangani:
- Server mengabaikan Range.
- Respons 200 ketika 206 diharapkan.
- Content-Range tidak cocok.
- Segmen gagal.
- Redirect berubah.
- Validator berubah.
- Pengguna membatalkan tugas.

Gunakan file sementara/segmen dan finalisasi yang aman. Pastikan segmen tidak overlap atau meninggalkan celah.

## Retry
- Bedakan error sementara dan permanen.
- Terapkan batas percobaan ulang dan jeda.
- Jangan retry tanpa batas.
- Hormati cancellation pengguna.
- Laporkan error akhir dengan jelas.

## Nama dan Lokasi File
- Sanitasi nama file.
- Cegah path traversal.
- Jangan menimpa file diam-diam.
- Sediakan kebijakan konflik yang jelas.
- Pastikan temporary file dibersihkan dengan aman.

## Integritas
- Verifikasi ukuran akhir jika diketahui.
- Gunakan checksum jika sumber menyediakan atau pengujian memerlukannya.
- Jangan mengklaim file valid hanya karena koneksi selesai.
- Jangan mengeksekusi file secara otomatis.

## Observabilitas
Catat event penting tanpa menyimpan data sensitif:
- task created
- task started
- progress
- paused/resumed
- retry
- failed
- completed
- verification result

## Pengujian
Ikuti skenario pada `../TESTING.md`.
