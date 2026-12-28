# FR-15 — Permukaan Headless (`ferdiumctl`)

## Tujuan

Menyediakan CLI headless yang memakai lapisan domain/storage/recipes yang sama
dengan aplikasi Tauri, agar operasi inti dapat diuji dan diotomasi tanpa
membuka jendela atau webview.

## Ruang lingkup

- Termasuk: `list`, `add`, `delete`, `reorder`, `validate-recipe`, `smoke`.
- Tidak termasuk: `import` Ferdium 7.x (menunggu FR-10), webview, notifikasi
  native, dan GUI.

Database dipilih lewat `--db <path>` atau variabel lingkungan `FERDIUM_DB`;
tidak ada path default supaya CLI tidak menyentuh data pengguna secara tidak
sengaja. Output berupa JSON.

## Perilaku

| Skenario | Given | When | Then |
|---|---|---|---|
| Daftar | DB berisi layanan | `ferdiumctl list --db a.sqlite3` | JSON array layanan berurutan |
| Tambah valid | resep katalog ada | `add --recipe whatsapp --name Kerja` | layanan tersimpan, JSON layanan |
| Resep tidak dikenal | katalog tidak memuat | `add --recipe tidak-ada` | error `validation.recipe_unknown` |
| Hapus | ID ada | `delete <id>` | layanan hilang |
| Urutkan | semua ID dikirim | `reorder id2 id1` | urutan tersimpan |
| Validasi resep | berkas TOML valid | `validate-recipe file.toml` | ringkasan resep, tanpa eksekusi kode |
| Smoke | tanpa GUI | `smoke` | migrasi + siklus buat/hapus lulus di DB memori |

## Kontrak

```text
ferdiumctl list --db <path>
ferdiumctl add --db <path> --recipe <id> --name <nama> [--team <tim>]
ferdiumctl delete --db <path> <service-id>
ferdiumctl reorder --db <path> <id>...
ferdiumctl validate-recipe <path>
ferdiumctl smoke
```

Kode error memakai kode domain/storage/resep yang sudah stabil.

## Acceptance

- [x] Test CLI: tambah/daftar/urutkan/hapus + persistensi DB
- [x] Test validasi nama dan resep tidak dikenal
- [x] Test validasi berkas resep tanpa eksekusi kode
- [x] Test `smoke` tanpa GUI
- [x] `just verify` (fallback `./scripts/verify.sh`) hijau

## Catatan implementasi

- Crate: `crates/ctl` (binary `ferdiumctl`), tanpa dependency baru di luar
  workspace.
- `import` belum tersedia karena FR-10 belum diimplementasikan.
- CLI menulis langsung lewat `Database`; belum ada rollback `WebviewHost`
  seperti jalur aplikasi karena host nyata belum ada di Phase 1.
