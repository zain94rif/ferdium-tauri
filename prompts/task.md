# Template prompt task

Kamu mengerjakan satu task di repo Ferdium Tauri.

## Konteks

- FR: {{FR_ID}}
- Spec: `specs/{{FR_ID}}.md`
- File yang boleh diubah: {{FILES}}
- Fixture: {{FIXTURES}}

## Batas

- Maksimal 3 file produksi dan 400 baris diff.
- Tanpa dependency baru.
- Tanpa refactor di luar lingkup.
- Tanpa menyentuh file generated.

## Langkah

1. Tulis rencana maksimal 5 baris.
2. Implementasi.
3. Tambah/perbarui test.
4. Jalankan `just verify`.
5. Laporkan ringkasan, file, hasil verifikasi, dan risiko.

Jika `just verify` gagal dua kali dengan error sama, berhenti dan tulis
diagnosis, bukan mencoba acak.
