# ADR-009 — Dukungan Linux setelah gate Phase 0 gagal

- Status: **Proposed** (menunggu keputusan pemilik produk)
- Tanggal: 2026-12-22
- Diperbarui: 2026-12-28
- Konteks: PRD §12.1, `docs/phase0-gate.md`, ADR-001, ADR-002

## Masalah

Gate Phase 0 di Linux/WebKitGTK menghasilkan campuran:

- isolasi sesi `data_directory`, notifikasi web → native, ketahanan inti saat
  satu `WebKitWebProcess` dibunuh, dan migrasi resep lama terbukti pada
  origin/akun terkontrol;
- benchmark 5 layanan menunjukkan RAM Tauri jauh di atas batas ≤ 70% baseline
  Electron (baseline terkontrol `electron_bench.js`, bukan profil Ferdium
  utuh);
- codec H.264/AAC dan VP8/Opus baru berfungsi setelah paket
  `gst-plugins-good` tersedia; lingkungan uji awal tidak memasangnya;
- notifikasi baru terbukti di Linux (1 platform), dan media baru diuji dengan
  fixture codec lokal—belum voice note/video call layanan nyata;
- login akun nyata dan platform Windows/macOS belum dapat diuji di lingkungan
  ini.

PRD §12.1 mewajibkan keputusan sadar bila gate gagal: (a) Tauri dengan
WebView2/CEF khusus Linux, (b) mempertahankan Electron dengan hardening, atau
(c) mengurangi cakupan platform.

## Rekomendasi

Jangan memulai implementasi penuh host webview Tauri untuk Linux berdasarkan
bukti saat ini. Prioritaskan opsi **(b) pertahankan Electron dengan hardening**.
Jangan beralih ke Tauri/WebKitGTK sampai ada eksperimen mitigasi yang
membuktikan target RAM 5 layanan terpenuhi (≤ 70% baseline Electron sesuai
§12.1; baseline terkontrol saat ini juga belum memenuhi target §13 ≤ 1,0 GB).
Opsi (a) hanya layak dipertimbangkan setelah benchmark dan uji media
menunjukkan perbaikan nyata; opsi (c) memerlukan persetujuan cakupan produk.

Keputusan final dan konsekuensi rilisnya belum diambil; status ADR tetap
Proposed agar tidak menjadi klaim GO yang tidak didukung data.

## Konsekuensi

- Implementasi `TauriWebviewHost` di `crates/webviews` ditunda; crate produk
  saat ini hanya berisi `RecordingHost`.
- Eksperimen Phase 0 tetap menjadi artefak reproducible; benchmark gagal tidak
  dihapus dan harus dilaporkan bersama hasil lain.
- Sebelum keputusan final: selesaikan uji akun nyata (≥ 8/10 layanan), uji
  Windows/macOS, ulangi benchmark dengan protokol §14 penuh (10 run, settle 60
  detik, skenario 0/1/5/10), dan uji voice note/video call layanan nyata.
