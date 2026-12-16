# Checklist review

1. Apakah diff hanya menyentuh lingkup task?
2. Apakah command baru punya validasi input dan kode error stabil?
3. Apakah data sensitif bisa masuk log atau fixture?
4. Apakah webview/API OS hanya diakses dari crate yang diizinkan?
5. Apakah test mencakup kasus batas dan kegagalan?
6. Apakah file masih ≤ 400 baris dan komponen ≤ 150 baris?
7. Apakah `just verify` benar-benar dijalankan?
8. Apakah perubahan kontrak disertai pembaruan tipe/test?
