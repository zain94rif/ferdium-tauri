# FR-XX — Judul

## Tujuan

Satu paragraf: perilaku yang ingin dicapai dan alasannya.

## Ruang lingkup

- Termasuk:
- Tidak termasuk:

## Perilaku

| Skenario | Given | When | Then |
|---|---|---|---|
| Tambah valid | katalog berisi resep | pengguna menambah layanan | layanan tersimpan dan muncul |
| Tambah tidak valid | nama kosong | pengguna menambah layanan | error `validation.service_name` |

## Kontrak

Command/event yang terlibat, tipe input/output, dan kode error.

## Acceptance

- [ ] Test unit untuk aturan murni
- [ ] Test storage untuk persistensi
- [ ] `just verify` hijau

## Catatan implementasi

Batasan, risiko, dan ADR terkait.
