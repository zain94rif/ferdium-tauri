# ADR-001 — Isolasi sesi per layanan

- Status: **Accepted untuk Linux/WebKitGTK, bersyarat untuk platform lain**
- Tanggal awal: 2026-12-16
- Diperbarui: 2026-12-18
- Konteks: FR-02, R-01, `docs/phase0-gate.md`

## Masalah

Ferdium lama menjalankan tiap layanan di `<webview>` Electron dengan partisi
sesi terpisah. Tauri memakai system webview; dukungan partisi/data store
berbeda per platform (WebView2, WKWebView, WebKitGTK).

## Keputusan

Gunakan **satu `data_directory` per layanan**. Di Linux ini diterjemahkan
menjadi `WebsiteDataManager` + `WebContext` berbeda per webview. Tauri 2.13
mengeksposnya lewat `WebviewWindowBuilder::data_directory(PathBuf)` (dan
`WebviewBuilder` untuk webview anak), jadi tidak perlu memanggil API GTK
langsung dari `crates/app`.

Isolasi dicapai tanpa proses helper tambahan. Proses webview masih dipisah
oleh WebKit per `WebContext`; menghentikan satu proses tidak menjatuhkan inti.

## Bukti

Eksperimen `experiments/phase0-isolation/` menjalankan dua webview dalam satu
proses dengan direktori data berbeda:

- Tauri 2.13 + wry/WebKitGTK: `WebviewWindowBuilder::data_directory` untuk
  origin HTTPS terkontrol (`https://example.com/`), dua webview tidak saling
  melihat cookie/localStorage, logout A tidak menghapus sesi B, dan cookie +
  localStorage bertahan setelah proses baru dibuka dengan `PHASE0_BASE` sama;
  berkas cookie persisten ada di `<base>/data/<label>/cookies`;
- fixture WebKitGTK mentah: cookie/localStorage A/B terisolasi, logout A aman,
  `SIGKILL` satu `WebKitWebProcess` tidak menjatuhkan inti; webview lain tetap
  merespons;
- prototipe Tauri tiga layanan (WhatsApp/Slack/Gmail) memuat ketiga URL di
  data directory terpisah dan tetap merespons setelah satu `WebKitWebProcess`
  dibunuh.

Perintah: `./scripts/phase0.sh` (lihat `docs/phase0-gate.md` untuk hasil mentah
dan batasannya).

## Alternatif yang ditolak

| Opsi | Alasan |
|---|---|
| Proses helper per layanan | Kompleks dan menaikkan RAM; belum diperlukan di Linux |
| Satu webview + ganti profil | Tidak mendukung dua akun aktif bersamaan |
| Partisi Electron lama | Tidak tersedia setelah rewrite ke Tauri |

## Keterbatasan

- Bukti cookie HTTPS memakai origin terkontrol `https://example.com/`, bukan
  login akun nyata WhatsApp/Slack/Gmail. Login dan kirim/terima pesan dengan
  kredensial asli belum diuji.
- Windows dan macOS belum diuji. Jika `data_directory` tidak tersedia atau
  tidak mengisolasi, buka ADR baru dengan opsi fallback (proses helper atau
  dukungan multi-akun dikurangi).
- Jangan mengklaim isolasi untuk layanan produksi sebelum uji akun nyata selesai
  (lihat langkah berikutnya di `docs/phase0-gate.md`).
- Benchmark 5 layanan pada mesin uji menunjukkan RSS Tauri jauh di atas 70%
  baseline Electron (lihat `docs/phase0-gate.md`), sehingga keputusan GO penuh
  belum dapat diambil meskipun isolasi teknis bekerja.

## Dampak implementasi

`crates/webviews` tetap menjadi satu-satunya tempat API webview. Implementasi
nyata harus menerima `ServiceId` dan direktori data per layanan, lalu
mengatur `data_directory` saat membuat webview. App tidak boleh menyimpan
cookie, token, atau isi pesan di log.
