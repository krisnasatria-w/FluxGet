# Panduan Kontribusi FluxGet

Terima kasih telah tertarik berkontribusi pada FluxGet.

## Sebelum Memulai
1. Baca `README.md`.
2. Baca `AGENTS.md` dan `RULES.md`.
3. Periksa issue atau pekerjaan yang sudah ada.
4. Untuk perubahan besar, diskusikan pendekatan terlebih dahulu.

## Alur Kontribusi
1. Buat branch dari branch utama yang aktif.
2. Kerjakan satu perubahan yang fokus.
3. Ikuti formatter dan linter proyek.
4. Tambahkan atau perbarui test.
5. Jalankan test dan build yang relevan.
6. Perbarui dokumentasi.
7. Ajukan pull request dengan ringkasan yang jelas.

## Konvensi Branch
Contoh:
- `feat/download-queue`
- `fix/resume-validation`
- `docs/update-installation`
- `refactor/download-service`

## Konvensi Commit
Gunakan format:
- `feat: add download queue`
- `fix: handle invalid content range`
- `docs: update setup guide`
- `test: add resume integration tests`
- `refactor: separate download service`

## Isi Pull Request
Sertakan:
- Tujuan perubahan.
- Ringkasan implementasi.
- Screenshot jika UI berubah.
- Test yang dijalankan dan hasilnya.
- Risiko atau batasan yang diketahui.

## Standar
- Jangan memasukkan rahasia atau kredensial.
- Jangan mengubah lisensi tanpa persetujuan pemilik proyek.
- Jangan mengklaim fitur selesai tanpa verifikasi.
- Jaga kompatibilitas dan kualitas kode.
