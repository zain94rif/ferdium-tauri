# ADR-002 — Strategi multi-webview

- Status: **Accepted**
- Tanggal: 2026-12-18
- Konteks: FR-02, FR-03, ADR-001

## Masalah

Tauri 2.13 menyediakan dua jalur:

1. `WebviewWindowBuilder` — satu jendela per webview, API stabil.
2. `Window::add_child(WebviewBuilder::new(...))` — beberapa webview dalam satu
   jendela, tetapi method ini berada di balik fitur Cargo `unstable`.

Kita perlu menempatkan banyak layanan tanpa memakai API yang bisa berubah
pada minor release.

## Keputusan

Gunakan **satu `WebviewWindow` per layanan** dengan `data_directory` unik
(lihat ADR-001). Jendela ini dibuat tanpa dekorasi sistem dan diposisikan oleh
shell UI agar tampak seperti panel layanan; sidebar React tetap menjadi satu
jendela utama.

Jangan mengaktifkan fitur `unstable` hanya untuk child-webview. Jika suatu
hari diperlukan, buat ADR baru dengan bukti kompatibilitas macOS/Windows.

## Konsekuensi

- Kelebihan: API stabil, isolasi direktori data jelas, crash satu webview
  tidak merusak shell.
- Kekurunan: pengelolaan fokus, posisi, resize, dan tray harus ditulis eksplisit.
- Shell UI tidak boleh menaruh webview di dalam DOM; webview tetap milik
  `crates/webviews`.

## Status saat ini

Belum diimplementasikan di `crates/webviews`. Scaffold Phase 1 hanya memuat
`RecordingHost`. Prototipe eksperimen Phase 0
(`experiments/phase0-isolation/src/bin/tauri_gate.rs`) sudah memakai satu
`WebviewWindow` per layanan dengan `data_directory` unik pada API stabil Tauri
2.13, termasuk tiga layanan nyata dan skenario benchmark 0/1/5 webview.
Implementasi `TauriWebviewHost` menunggu keputusan gate penuh
(`docs/phase0-gate.md`).
