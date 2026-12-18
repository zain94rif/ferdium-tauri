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

- cookie `A`/`B` hanya terlihat di webview masing-masing;
- `localStorage` hanya terlihat di webview masing-masing;
- logout di A tidak menghapus sesi B;
- `SIGKILL` pada satu `WebKitWebProcess` tidak menjatuhkan inti; webview lain tetap
  merespons;
- direktori data yang sama dibuka oleh proses baru masih memuat `localStorage`.

Perintah: `./scripts/phase0.sh`.

## Alternatif yang ditolak

| Opsi | Alasan |
|---|---|
| Proses helper per layanan | Kompleks dan menaikkan RAM; belum diperlukan di Linux |
| Satu webview + ganti profil | Tidak mendukung dua akun aktif bersamaan |
| Partisi Electron lama | Tidak tersedia setelah rewrite ke Tauri |

## Keterbatasan

- Bukti cookie berasal dari halaman `file://` dengan `CookieManager`, bukan
  dari login HTTPS nyata. Persistensi cookie lintas restart belum terbukti.
- Windows dan macOS belum diuji. Jika `data_directory` tidak tersedia atau
  tidak mengisolasi, buka ADR baru dengan opsi fallback (proses helper atau
  dukungan multi-akun dikurangi).
- Jangan mengklaim isolasi untuk layanan produksi sebelum uji HTTPS nyata
  selesai (lihat langkah berikutnya di `docs/phase0-gate.md`).

## Dampak implementasi

`crates/webviews` tetap menjadi satu-satunya tempat API webview. Implementasi
nyata harus menerima `ServiceId` dan direktori data per layanan, lalu
mengatur `data_directory` saat membuat webview. App tidak boleh menyimpan
cookie, token, atau isi pesan di log.
