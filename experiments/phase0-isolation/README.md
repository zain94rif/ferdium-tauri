# Eksperimen Phase 0 — feasibility gate Linux/WebKitGTK

Bukan produk dan bukan bagian dari workspace Cargo utama. Tujuannya hanya
menguji tujuh eksperimen PRD §12.1 dan ADR-001/002 sebelum host webview nyata
dibangun. Hasil dan blocker ada di `docs/phase0-gate.md`.

## Cara jalankan

```bash
cd ../..                 # root ferdium-tauri
./scripts/phase0.sh      # build + isolasi + 3 layanan + notifikasi + media + resep
./scripts/phase0-bench.sh # benchmark release Tauri vs baseline Electron
```

Prasyarat: `xvfb-run`, `ffmpeg`, `python3-gi`, `dbus-daemon`, dan plugin
GStreamer (`gst-plugins-good`, termasuk demuxer/codec yang diuji). Jika plugin
berada di luar prefix sistem, set
`PHASE0_GST_PLUGIN_PATH=/path/ke/gstreamer-1.0`.

Tanpa Xvfb, jalankan binary di lingkungan dengan `DISPLAY`.

## Isi

- `src/main.rs`: fixture WebKitGTK mentah (dua `WebView` dengan
  `WebsiteDataManager` berbeda, `file://`). Menguji cookie/localStorage A/B,
  logout A, `SIGKILL` satu `WebKitWebProcess`, dan persistensi localStorage B.
- `src/bin/tauri_gate.rs`: harness Tauri 2 dengan `WebviewWindowBuilder`
  + `data_directory` unik per layanan. Mode lewat `PHASE0_MODE`:
  - `isolation` / `isolation-inspect`: dua akun pada origin HTTPS yang sama,
    termasuk persistensi cookie + localStorage lintas restart;
  - `services`: memuat WhatsApp/Slack/Gmail lalu membunuh satu
    `WebKitWebProcess`;
  - `notification`: Web Notification → `show-notification` → D-Bus
    `org.freedesktop.Notifications.Notify`;
  - `media`: decode + putar fixture `media.html` (MP4 H.264/AAC, WebM VP8/Opus);
  - `bench`: 0..5 webview layanan untuk pengukuran startup/RAM.
- `src/bin/recipe_migration.rs`: migrasi metadata `package.json` resep Ferdium
  lama ke manifest v2 dan validasi lewat `ferdium-recipes`.
- `bench.py` + `electron_bench.js`: benchmark RSS/PSS total proses via
  `/proc/<pid>/smaps_rollup` untuk `tauri_gate` dan baseline Electron 43 yang
  memuat URL layanan yang sama di partisi terpisah. Default 1 run, settle 5
  detik, skenario 0/1/5. Protokol penuh PRD §14 lewat env `PHASE0_RUNS=10`,
  `PHASE0_SETTLE=60`, `PHASE0_SCENARIOS=0,1,5,10` (belum dijalankan penuh).
- `mock_notify.py`: server D-Bus `org.freedesktop.Notifications` tiruan.
- `media.html`: fixture `<video>` yang melaporkan `canPlayType`, metadata, dan
  progres pemutaran.
- `fixtures/legacy-whatsapp.package.json`: fallback bila resep Ferdium lokal
  tidak tersedia.

## Batasan

- Bukti cookie HTTPS memakai origin terkontrol `https://example.com/`, bukan
  login akun nyata.
- Dependensi `tauri` / `tauri-build` sengaja ditambahkan hanya di eksperimen ini
  untuk membuktikan ADR-001/002; bukan bagian `just verify`.
- Lihat `docs/phase0-gate.md` untuk status gate, angka benchmark, dan blocker.
