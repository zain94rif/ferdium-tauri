# Memo Phase 0 — Go/No-Go (parsial)

- Tanggal: 2026-12-18
- Ruang lingkup: Linux, WebKitGTK 4.1 (pustaka 2.54.4), Tauri 2.13
- Bukti: `experiments/phase0-isolation/`, dijalankan lewat `./scripts/phase0.sh`

## Keputusan

**GO bersyarat** untuk arsitektur isolasi sesi di Linux/WebKitGTK. Kita boleh
membangun host webview dengan satu `data_directory` per layanan.

**BELUM GO** untuk komitmen penuh rewrite: kriteria gate yang memerlukan
layanan nyata, benchmark RAM/media, dan platform lain belum diuji.

## Hasil eksperimen

| # | Pemeriksaan | Hasil |
|---|---|---|
| 1 | Dua `WebContext` + `WebsiteDataManager` dengan direktori data berbeda dalam satu proses | Berhasil |
| 2 | Cookie `session=A` dan `session=B` tidak saling terlihat | Lulus |
| 3 | `localStorage` A dan B tidak saling terlihat | Lulus |
| 4 | Logout A menghapus sesi A | Lulus |
| 5 | Logout A tidak memengaruhi sesi B | Lulus |
| 6 | Satu `WebKitWebProcess` di-`SIGKILL`: inti dan webview lain tetap hidup | Lulus |
| 7 | `localStorage` B terbaca lagi oleh proses baru dengan direktori data sama | Lulus |
| 8 | Cookie tetap ada setelah proses dibuka ulang | **Belum terbukti** (fixture `file://`) |

Ringkasan runner: `7 pass, 0 fail` untuk pemeriksaan 1–7. Detail ada di log
`-- state A`, `-- state B`, dan `-- inspect` pada skrip.

Catatan penting: WebKitGTK 2.54 menolak pendaftaran skema `https` buatan
(`Registering special URI scheme https is no longer allowed`), sehingga uji
cookie memakai halaman `file://` lokal plus `CookieManager`. Ini **bukan**
pengganti uji login HTTPS nyata.

## Status kriteria PRD §12.1

| Kriteria | Status |
|---|---|
| ≥ 8/10 layanan target login dan kirim/terima pesan | Belum diuji |
| Isolasi sesi terbukti pada platform utama | Linux: ya (fixture). macOS/Windows: belum |
| RAM 5 layanan ≤ 70% baseline Electron | Belum diukur |
| Tidak ada crash inti saat satu webview dimatikan paksa | Linux: ya |

## Keputusan turunan

- ADR-001: isolasi per layanan diterima untuk Linux/WebKitGTK (bersyarat).
- ADR-002: satu `WebviewWindow` per layanan memakai API stabil, bukan
  child-webview `unstable`.

## Risiko yang masih terbuka

- Persistensi cookie lintas restart belum teruji pada origin HTTPS nyata.
- WebAuthn, codec, DRM, dan notifikasi native belum diuji.
- Satu `WebContext` memakai satu `WebKitWebProcess` di mesin uji; membunuh
  proses itu mematikan webview milik konteks tersebut, bukan seluruh aplikasi.
- Multi-webview satu jendela di Tauri 2.13 masih berada di balik fitur
  `unstable`.

## Langkah berikutnya sebelum gate penuh

1. Uji login dua akun pada layanan HTTPS nyata (mulai WhatsApp, Slack, Gmail)
   dan verifikasi cookie setelah restart.
2. Uji kanal notifikasi web → native minimal di Linux.
3. Benchmark startup dan RAM untuk 5 layanan, bandingkan dengan baseline.
4. Uji codec/voice note/video call minimal dua layanan.
5. Ulangi gate isolasi di Windows (WebView2) dan macOS (WKWebView).
