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
- Untuk eksperimen Phase 0: `xvfb-run`, `ffmpeg`, `dbus-daemon`, dan
  `gst-plugins-good` (uji codec H.264/AAC + VP8/Opus)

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
| `crates/ctl` | CLI headless `ferdiumctl` (FR-15) |
| `crates/app` | Binary Tauri, command, state |
| `ui/` | React + TypeScript + Vite |
| `specs/` | Spesifikasi per FR |
| `docs/adr/` | Keputusan arsitektur |

## CLI headless

```bash
cargo run -p ferdium-ctl -- smoke
cargo run -p ferdium-ctl -- list --db /tmp/ferdium.sqlite3
cargo run -p ferdium-ctl -- add --db /tmp/ferdium.sqlite3 \
  --recipe whatsapp --name Kerja
```

Detail kontrak ada di `specs/FR-15-headless-cli.md`. `import` belum tersedia
(menunggu FR-10).

## Phase 0

Harness feasibility gate Linux/WebKitGTK ada di
`experiments/phase0-isolation/`:

```bash
just phase0          # isolasi HTTPS, 3 layanan, notifikasi, media, migrasi resep
./scripts/phase0.sh  # alternatif tanpa just
just phase0-bench    # benchmark Tauri vs baseline Electron
```

Hasil, bukti, dan blocker ada di `docs/phase0-gate.md` serta `docs/adr/`.
Status gate **belum GO penuh**: isolasi, cold start, notifikasi, dan migrasi
resep terbukti di Linux; login akun nyata, Windows/macOS, dan beberapa media
layanan belum teruji; benchmark RAM 5 layanan belum memenuhi target ≤ 70%
baseline Electron.

## Batasan yang Disengaja

- Belum ada webview layanan nyata di crate produk; `RecordingHost` hanya
  mencatat operasi. Prototipe webview ada di eksperimen Phase 0.
- `crates/webviews` belum mengimplementasikan isolasi sesi; keputusan ada di
  `docs/adr/0001-webview-isolation.md`.
- Resep masih katalog bawaan; validasi migrasi `.tar.gz` ada di eksperimen
  Phase 0, impor produk menyusul.
- Belum ada auto-update dan notifikasi native di produk.

## Lisensi

Apache-2.0. Lihat `LICENSE`.
