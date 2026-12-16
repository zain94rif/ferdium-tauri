# ADR-001 — Isolasi sesi per layanan

- Status: **Proposed** (menunggu Phase 0)
- Tanggal: 2026-12-16
- Konteks: FR-02, R-01

## Masalah

Ferdium lama menjalankan tiap layanan di `<webview>` Electron dengan partisi
sesi terpisah. Tauri memakai system webview; dukungan partisi/data store
berbeda per platform (WebView2, WKWebView, WebKitGTK).

## Keputusan yang dicari

1. Apakah dua webview bisa memiliki cookie/localStorage/cache terpisah?
2. Apakah pemisahan bisa dilakukan per layanan tanpa proses terpisah?
3. Apa fallback bila platform tidak mendukung partisi?

## Opsi

| Opsi | Kelebihan | Kekurangan |
|---|---|---|
| Data directory per webview | Didukung sebagian platform | Konsumsi disk, perilaku per OS |
| Proses helper per layanan | Isolasi kuat | Kompleks, memori naik |
| Satu webview + ganti profil | Sederhana | Tidak bisa multi-akun bersamaan |

## Kriteria lulus

- Dua akun layanan sama, cookie tidak bocor.
- Logout satu tidak memengaruhi yang lain.
- Crash satu tidak menjatuhkan inti.

## Hasil

_TBD setelah Phase 0. Jangan mengklaim isolasi sebelum diuji._
