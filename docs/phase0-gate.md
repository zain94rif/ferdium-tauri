# Memo Phase 0 — Go/No-Go

- Tanggal: 2026-12-22 (verifikasi ulang benchmark & gate: 2026-12-28)
- Mesin: Linux CachyOS x86_64 (kernel 6.18.68-1-cachyos-lts), Intel Core
  i7-8665U (8 logical CPU), RAM 30 GiB, Xvfb 1280x800x24, akselerasi GPU
  dimatikan
- Runtime: WebKitGTK 4.1 (pustaka 2.54.5), Tauri 2.13.1/wry 0.58.2,
  Electron 43.8.9 (baseline benchmark), Ferdium 7.2.3 (fixture resep lama)
- Harness: `experiments/phase0-isolation/`
- Perintah: `./scripts/phase0.sh`, `./scripts/phase0-bench.sh`
- Cakupan kode: semua hasil berasal dari harness eksperimen. Crate produk
  `crates/webviews` masih memakai `RecordingHost` dan belum berisi webview
  Tauri nyata; notifikasi native produk juga belum diimplementasikan.

## Keputusan

**BELUM GO (NO-GO untuk klaim penuh rewrite).**

Isolasi data, ketahanan inti saat satu proses web dibunuh, notifikasi
web → native, migrasi resep, dan render codec terbukti di Linux/WebKitGTK
dengan batasan yang dicatat di bawah. Namun kriteria benchmark RAM 5 layanan
**gagal jauh** (RSS Tauri 150–161% baseline Electron, target ≤ 70%), login akun
nyata belum diuji, Windows/macOS belum diuji, dan media layanan nyata belum
diuji. Rekomendasi fallback ada di
`docs/adr/0009-linux-gate-fallback.md` (status Proposed).

## Hasil 7 eksperimen PRD §12.1

| # | Eksperimen | Hasil | Bukti / batasan |
|---|---|---|---|
| 1 | Prototipe 3 webview layanan (WhatsApp, Slack, Gmail) | **LULUS untuk pemuatan halaman pada 3 jendela terpisah (belum login; satu-jendela belum diuji)** | PRD §12.1 menulis “satu jendela”; implementasi mengikuti ADR-002 yaitu satu `WebviewWindow` per layanan dengan `data_directory` terpisah. Ketiga URL `web.whatsapp.com`, `app.slack.com/client`, `mail.google.com` selesai dimuat (`readyState=complete`, `Notification` tersedia), direktori data masing-masing terisi. Bukan uji login/kirim-terima pesan, dan child-webview dalam satu jendela (API `unstable`) tidak diuji. |
| 2 | Dua akun layanan sama: isolasi cookie/localStorage | **LULUS pada origin HTTPS terkontrol** | Dua webview pada `https://example.com/` dengan data directory berbeda: cookie/localStorage A/B tidak saling terlihat, logout A tidak menghapus B, dan cookie + localStorage bertahan setelah restart proses baru (cookie persisten di `<base>/data/<label>/cookies`). Login dua akun nyata belum diuji. |
| 3 | Notifikasi web → native | **LULUS Linux (1 platform; Windows/macOS belum)** | `PermissionKind::Notifications` → `webkit_web_view.connect_show_notification` → D-Bus `org.freedesktop.Notifications.Notify`; mock server menangkap `NOTIFY Phase 0 \| notifikasi web ke native`. Windows/macOS belum diuji, jadi eksperimen 3 (3 platform atau 2 platform + laporan) belum terpenuhi penuh. |
| 4 | Kill satu proses webview → inti tetap hidup | **LULUS Linux** | `SIGKILL` satu `WebKitWebProcess` pada prototipe 3 layanan: proses inti tetap hidup dan ketiga webview merespons `eval` setelah 2 detik (`3/3`). Fixture WebKitGTK mentah juga bertahan setelah satu proses dibunuh. |
| 5 | Benchmark RAM/startup vs baseline Electron | **GAGAL kriteria RAM** | Lihat bagian Benchmark. RSS 5 layanan: 3-run p50 Tauri 3282 MiB vs Electron 2190 MiB (150% baseline; p95 183%), single-run 161%; target ≤ 70%. PSS 3-run p50 1684 MiB vs 958 MiB (176%). Cold start `ui_ready` single-run 0 layanan Tauri 106 ms vs Electron 315 ms, 1 layanan 215 ms vs 343 ms, 5 layanan 456 ms vs 364 ms; 3-run 5 layanan p50 428 ms vs 381 ms. |
| 6 | Render codec/media (H.264/AAC, VP8/Opus) | **PARSIAL (codec lokal lulus bersyarat; 2 layanan nyata belum)** | Fixture media lokal: MP4 H.264/AAC dan WebM VP8/Opus sama-sama `canPlay="probably"`, metadata 320×180 termuat, `played=true`, `currentTime>0` di WebKitGTK. Lingkungan uji awal **tidak** memiliki `gst-plugins-good` (`qtdemux`, `matroskademux`, dll.) sehingga tanpa plugin render gagal `MEDIA_ERR_SRC_NOT_SUPPORTED`; uji lulus setelah plugin `gst-plugins-good 1.28.10` (-2 saat uji awal, -3 pada verifikasi akhir) disediakan lewat `PHASE0_GST_PLUGIN_PATH` (diekspor dari paket distro ke direktori uji sementara). Voice note/video call layanan nyata belum diuji. |
| 7 | Validasi satu resep lama → manifest v2 | **LULUS (metadata deklaratif)** | `package.json` legacy WhatsApp 3.5.8 (dari `/opt/ferdium-bin/recipes/whatsapp.tar.gz`, fallback fixture) dimigrasikan ke manifest v2 dan lolos `ferdium_recipes::Manifest::parse`; field id/nama/versi/URL/sound setara. JS/CSS legacy (`webview.js`, `index.js`, dll.) tidak dieksekusi dan perlu port manual. |

## Status kriteria lulus PRD §12.1

| Kriteria | Status | Bukti |
|---|---|---|
| ≥ 8/10 layanan target login dan kirim/terima pesan | **Belum teruji / blocked** | Tidak ada kredensial layanan nyata di lingkungan ini; hanya 3 halaman login yang berhasil dimuat. Tidak boleh diklaim lulus. |
| Isolasi sesi terbukti pada platform utama | **Linux lulus (origin terkontrol); Windows/macOS belum** | Lihat eksperimen 2; hanya Linux/WebKitGTK yang tersedia di mesin ini. |
| RAM 5 layanan ≤ 70% baseline Electron | **GAGAL** | RSS 3-run p50 150% baseline (p95 183%; PSS 176%); single-run 161% RSS (PSS 188%). Target berarti Tauri ≤ 1533 MiB untuk baseline Electron 3-run p50 2190 MiB. |
| Tidak ada crash inti saat satu webview dimatikan paksa | **Lulus Linux** | Lihat eksperimen 4; Windows/macOS belum diuji. |

## Benchmark

Protokol yang dijalankan: release build `tauri_gate`, Electron 43.8.9,
Xvfb, GPU dimatikan, RSS total semua proses aplikasi via
`/proc/<pid>/smaps_rollup` (PSS dicatat sebagai pembanding), `ui_ready` dari
spawn proses sampai event siap prototipe. Baseline Electron adalah harness
minimal `electron_bench.js` yang memuat URL dan partisi terpisah yang sama,
**bukan** aplikasi Ferdium produksi; angka ini adalah baseline terkontrol,
bukan angka Ferdium utuh. Ini **belum** protokol §14 penuh: satu run untuk
0/1/5 layanan (settle 5 detik) dan tiga run untuk 5 layanan (settle 10 detik);
10 layanan, 3 layanan video call, dan settle 60 detik/10 run belum dijalankan.

Run tunggal (release, settle 5 detik):

| Layanan | App | ui_ready | all_loaded | RSS | PSS |
|---|---|---|---|---|---|
| 0 | Tauri | 106 ms | 106 ms | 164.6 MiB | 55.8 MiB |
| 0 | Electron | 315 ms | 317 ms | 422.1 MiB | 99.8 MiB |
| 1 | Tauri | 215 ms | 3518 ms | 1148.9 MiB | 709.5 MiB |
| 1 | Electron | 343 ms | 6362 ms | 962.4 MiB | 387.6 MiB |
| 5 (distinct) | Tauri | 456 ms | 13527 ms | 3579.0 MiB | 1881.9 MiB |
| 5 (distinct) | Electron | 364 ms | 11829 ms | 2230.5 MiB | 998.5 MiB |

Tiga run 5 layanan (release, settle 10 detik; p50/p95 nearest-rank):

| Layanan | App | ui_ready p50 / p95 | all_loaded p50 / p95 | RSS p50 / p95 | PSS p50 / p95 |
|---|---|---|---|---|---|
| 5 (distinct) | Tauri | 428 / 431 ms | 10489 / 12289 ms | 3281.9 / 4020.1 MiB | 1684.3 / 2040.3 MiB |
| 5 (distinct) | Electron | 381 / 383 ms | 11642 / 17892 ms | 2190.0 / 2202.4 MiB | 958.0 / 975.2 MiB |

Rasio 3-run p50 Tauri/Electron = **149.9% RSS** (p95 = **182.5%**; PSS p50 =
**175.8%**). Pada 3 run ini `all_loaded` Tauri lebih cepat (10.5 s vs 11.6 s),
tetapi target kriteria RAM tetap jauh tidak terpenuhi.

Catatan: 5 layanan memakai 5 URL berbeda (WhatsApp, Slack, Gmail, Telegram,
Discord) dengan data directory/partisi terpisah. Nominal `ui_ready` prototipe
adalah kesiapan pembuatan jendela/webview, bukan kesiapan shell UI produk.
Pada 0 layanan Tauri lebih ringan dan cepat; mulai 1 layanan RSS/PSS Tauri
melampaui Electron dan pada 5 layanan mencapai 150–161% RSS / 176–188% PSS
baseline.

## Reproduksi dan prasyarat

- `./scripts/phase0.sh` (fallback `just phase0`): build eksperimen, isolasi
  fixture + HTTPS lintas restart, 3 layanan + kill, notifikasi D-Bus, media,
  migrasi resep. Membutuhkan `xvfb-run`, `ffmpeg`, `python3-gi`, `dbus-daemon`.
- Media membutuhkan `gst-plugins-good` (dan codec GStreamer) atau
  `PHASE0_GST_PLUGIN_PATH=/path/plugin/gstreamer-1.0`. Tanpa itu eksperimen
  media akan gagal dan gate tidak boleh dianggap lulus.
- `./scripts/phase0-bench.sh` (fallback `just phase0-bench`): benchmark release
  Tauri vs Electron; opsi `PHASE0_RUNS`, `PHASE0_SETTLE`, `PHASE0_SCENARIOS`.
  Membutuhkan Electron di `/usr/lib/electron43/electron` atau path lain lewat
  `PHASE0_ELECTRON`.
- Log pengujian ditulis ke direktori sementara (misalnya `/tmp/opencode/`)
  dan tidak di-commit; jalankan ulang perintah di atas untuk mereproduksi.
- Verifikasi lokal terakhir (2026-12-28): `./scripts/phase0.sh` dengan
  `PHASE0_GST_PLUGIN_PATH` hasil `8 pass, 0 fail`; `./scripts/verify.sh`
  selesai `OK` (UI build, fmt, clippy, 33 test Rust, typecheck UI).

## Langkah berikutnya sebelum gate penuh

1. Uji akun nyata pada ≥ 10 layanan target (login, kirim/terima pesan) di
   lingkungan dengan kontainer/browser bersih; catat matriks lulus/gagal.
2. Ulangi gate isolasi dan kill di Windows (WebView2) dan macOS (WKWebView).
3. Ulangi benchmark dengan protokol §14 penuh (10 run, settle 60 detik,
   skenario 0/1/5/10, 3 layanan video call) dan investigasi memori WebKitGTK
   (proses network/web per konteks, GPU/software rendering, release packaging).
4. Uji voice note dan video call layanan nyata dua layanan; verifikasi
   dependensi GStreamer pada paket distribusi Linux.
5. Ambil keputusan ADR-009 (fallback Linux) berdasarkan data di atas.
