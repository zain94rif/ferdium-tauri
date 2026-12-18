# Eksperimen Phase 0 — isolasi sesi WebKitGTK

Bukan produk dan bukan bagian dari workspace Cargo utama. Tujuannya hanya
membuktikan atau membantah ADR-001 sebelum host webview nyata dibangun.

## Cara jalankan

```bash
cd ../..                 # root ferdium-tauri
./scripts/phase0.sh      # otomatis build + jalankan + uji buka ulang
```

Tanpa Xvfb, jalankan `cargo run --manifest-path experiments/phase0-isolation/Cargo.toml`
di lingkungan dengan `DISPLAY`.

## Yang diuji

Dua `WebView` dalam satu proses, masing-masing memakai `WebsiteDataManager`
dengan `base_data_directory` berbeda. Halaman uji berasal dari `file://`
lokal sehingga tidak ada server HTTP, port, atau listener jaringan.

Pemeriksaan:

1. cookie `session=A` / `session=B` tidak bocor lintas webview;
2. `localStorage` tidak bocor lintas webview;
3. logout A hanya menghapus sesi A;
4. `SIGKILL` pada salah satu `WebKitWebProcess` tidak menjatuhkan inti dan
   webview lain tetap merespons;
5. proses baru yang membuka direktori data B masih melihat `localStorage` B.

## Batasan

Cookie persisten lintas restart belum terbukti pada fixture `file://`.
WebKitGTK 2.54 menolak pendaftaran skema `https` buatan, jadi uji login HTTPS
nyata masih mandatory. Lihat `docs/phase0-gate.md`.
