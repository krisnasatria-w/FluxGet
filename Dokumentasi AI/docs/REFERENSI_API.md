# Referensi API Internal FluxGet

Dokumen ini akan diisi setelah framework dan batas komunikasi frontend/backend ditetapkan.

## Kontrak Use Case yang Direncanakan

### createDownload
Input konseptual:
- URL sumber
- Nama file opsional
- Lokasi tujuan
- Opsi download

Output:
- Identitas tugas
- Status awal

### pauseDownload
Input:
- ID tugas

Output:
- Status hasil operasi

### resumeDownload
Input:
- ID tugas

Output:
- Status hasil operasi

### cancelDownload
Input:
- ID tugas

Output:
- Status hasil operasi

### listDownloads
Input opsional:
- Filter status
- Kata pencarian
- Pagination

Output:
- Daftar tugas download

### updateSettings
Input:
- Pengaturan yang diizinkan

Output:
- Status penyimpanan

## Ketentuan
Kontrak aktual harus menggunakan tipe data dan error model yang konsisten. Jangan mengimplementasikan API ini secara spekulatif sebelum arsitektur ditetapkan.
