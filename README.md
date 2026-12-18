# Ferdium Tauri

Rewrite Ferdium (Electron) ke **Tauri 2 + Rust**, dengan target resource lebih
kecil dan alur kerja yang ramah agent AI.

Status: **kerangka awal (Phase 1)**. Webview layanan belum diimplementasikan;
fokus saat ini adalah domain, storage SQLite, command Tauri, dan UI shell.

## Prasyarat

- Rust 1.82+ (diuji pada 1.100)
- Node 20+ dan Bun 1.x
- Linux: `webkit2gtk-4.1`, `gtk+-3.0`, `libsqlite3` (untuk build Tauri)
- `just` (opsional; tersedia fallback `scripts/verify.sh`)

## Mulai

```bash
bun install --cwd ui
just dev-ui       # terminal 1: Vite di localhost:1420
just dev-app      # terminal 2: aplikasi Tauri
just verify       # build UI + fmt + clippy + test + typecheck
```

Alternatif tanpa `just`:

```bash
./scripts/verify.sh
```

## Struktur

| Path | Isi |
|---|---|
| `crates/domain` | Tipe inti, ID, validasi |
| `crates/storage` | SQLite, migrasi, repository |
| `crates/recipes` | Manifest resep v2 + badge |
| `crates/notify` | DND, dedupe, keputusan notifikasi |
| `crates/webviews` | Trait host webview + implementasi rekam |
| `crates/app` | Binary Tauri, command, state |
| `ui/` | React + TypeScript + Vite |
| `specs/` | Spesifikasi per FR |
| `docs/adr/` | Keputusan arsitektur |

## Phase 0

Gate isolasi sesi Linux/WebKitGTK sudah dijalankan: `./scripts/phase0.sh`.
Hasil dan batasnya ada di `docs/phase0-gate.md` dan `docs/adr/`.

## Batasan yang Disengaja

- Belum ada webview layanan nyata; `RecordingHost` hanya mencatat operasi.
- Belum ada isolasi sesi; keputusan ada di `docs/adr/0001-webview-isolation.md`.
- Resep masih katalog bawaan; impor `.tar.gz` menyusul.
- Belum ada auto-update dan notifikasi native.

## Lisensi

Apache-2.0. Lihat `LICENSE`.
