# AGENTS.md — aturan kerja agent

Dokumen ini mengikat semua agent yang mengubah repositori ini.

## Perintah

| Perintah | Fungsi |
|---|---|
| `just verify` | Definisi selesai: build UI, fmt, clippy, test, typecheck |
| `just test` | Test Rust + typecheck UI |
| `just check` | Build UI, format, lint, typecheck |
| `just dev-ui` | Vite di localhost:1420 |
| `just dev-app` | Aplikasi Tauri (butuh Vite berjalan) |
| `./scripts/verify.sh` | Fallback tanpa `just` |
| `just phase0` | Gate isolasi WebKitGTK (Butuh Xvfb) |

Jangan melaporkan selesai sebelum `just verify` (atau fallback) hijau.

## Batas ukuran

- File produksi ≤ 400 baris.
- Komponen React ≤ 150 baris.
- Satu task ≤ 3 file produksi dan ≤ 400 baris diff.

## Aturan wajib

1. Satu task hanya untuk satu FR/sub-perilaku.
2. Jangan menambah dependency tanpa alasan tertulis di deskripsi task.
3. Jangan memakai `unwrap`/`expect` pada input pengguna.
4. Jangan menambah server HTTP, port, atau listener jaringan.
5. Jangan mengakses API webview di luar `crates/webviews`.
6. Log tidak boleh memuat cookie, token, atau isi pesan.
7. File generated tidak boleh diedit manual.
8. Refactor di luar lingkup task dilarang.

## Alur kerja

1. Baca `specs/FR-xx.md` dan file terkait.
2. Tulis rencana maksimal 5 baris. Berhenti bila menyentuh > 3 file.
3. Implementasi + test.
4. Jalankan `just verify`.
5. Laporkan: ringkasan, file berubah, hasil verifikasi, risiko.

Jika gagal dua kali dengan error yang sama, berhenti dan tulis diagnosis.

## Peta modul

- `domain` tidak boleh bergantung pada Tauri atau SQLite.
- `storage` tidak boleh bergantung pada UI.
- `webviews` satu-satunya tempat API webview.
- `app` merangkai semuanya; jangan menaruh logika bisnis di sini.
