# Rancangan Struktur Data FluxGet

Dokumen konseptual; skema final mengikuti database yang dipilih.

## DownloadTask
Field konseptual:
- id
- source_url
- file_name
- destination_path
- status
- total_bytes (opsional)
- downloaded_bytes
- current_speed
- created_at
- updated_at
- started_at (opsional)
- completed_at (opsional)
- error_code (opsional)
- error_message (opsional)
- validator (ETag/Last-Modified jika tersedia)
- resume_metadata (opsional)

## DownloadSegment
Digunakan jika multi-connection diterapkan:
- id
- task_id
- start_byte
- end_byte
- downloaded_bytes
- status
- temporary_path

## AppSettings
Contoh pengaturan:
- default_download_directory
- max_concurrent_downloads
- max_connections_per_download
- bandwidth_limit
- theme
- notifications_enabled
- clipboard_monitoring_enabled

## Aturan
- Jangan menyimpan credential URL secara terbuka jika mengandung token sensitif tanpa pertimbangan keamanan.
- Terapkan migrasi skema.
- Simpan state secara konsisten.
- Jangan menganggap field opsional selalu tersedia.
- Hindari menyimpan data turunan yang dapat dihitung ulang kecuali ada alasan performa.
