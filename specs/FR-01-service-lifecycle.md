# FR-01 — Siklus Hidup Layanan

## Tujuan

Pengguna dapat menambah, mengubah, mengurutkan, menonaktifkan, dan menghapus
layanan. Operasi tulis harus atomik dan hasilnya bertahan setelah restart.

## Ruang lingkup

- Termasuk: tambah, daftar, hapus, urutkan ulang.
- Tidak termasuk: edit detail, enable/disable UI, webview nyata (Phase 2).

## Perilaku

| Skenario | Given | When | Then |
|---|---|---|---|
| Tambah valid | resep `whatsapp` ada | buat `{name: "Kerja", recipeId: "whatsapp"}` | service tersimpan, `sortOrder` = akhir |
| Nama kosong | — | buat dengan nama `"  "` | error `validation.service_name` |
| Resep tidak dikenal | katalog tidak memuat `x` | buat dengan `recipeId: "x"` | error `validation.recipe_unknown` |
| Hapus | service ada | hapus | service hilang, host menerima `remove` |
| Urutkan | 3 service | kirim urutan terbalik | `sortOrder` 0..2 sesuai input |
| Persistensi | database file | buka ulang | daftar dan urutan sama |

## Kontrak

```text
list_services() -> Service[]
create_service({ recipeId, name, team? }) -> Service
delete_service(id) -> ()
reorder_services(ids) -> ()
```

Kode error: `validation.service_name`, `validation.recipe_unknown`,
`storage.not_found`, `storage.internal`.

## Acceptance

- [x] Test storage: create/list/reorder/delete/persist
- [x] Test validasi domain
- [x] Command Tauri memakai `AppState` yang sama
- [x] UI: tambah/hapus/urutkan lewat tombol (drag-and-drop menyusul)
- [x] `just verify` hijau

## Catatan

Webview belum dibuat. `create_service` memanggil `WebviewHost::ensure`, tetapi
implementasi saat ini hanya mencatat operasi.
