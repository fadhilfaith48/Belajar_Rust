# Latihan Rust

Folder ini berisi soal latihan untuk menguatkan materi 01–10.

## Cara pakai

1. Buka file test di folder `tests/` (mis. `tests/latihan_01.rs`).
2. Isi fungsi-fungsi yang masih `todo!()`.
3. Jalankan test:

```bash
cargo test --test latihan_01
cargo test --test latihan_02
cargo test --test latihan_03

# jalankan satu test tertentu
cargo test --test latihan_01 nama_test
```

4. Kalau stuck, lihat petunjuk di `latihan/01-dasar.md` (dst) dan kunci jawaban di `latihan/solusi/`.

## Catatan

- Test sengaja memakai `todo!()` supaya gagal sebelum kamu isi.
- Kunci jawaban ada di `latihan/solusi/` sebagai referensi belajar (bukan untuk dicopas duluan 🙂).
- Usahakan baca pesan error compiler/test dulu — itu bagian penting dari belajar Rust.
