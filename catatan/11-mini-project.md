# 11 — Mini Project: To-Do List CLI

## Tujuan

Menggabungkan materi sebelumnya dalam satu program kecil:
- `struct` + `impl` (`Tugas`, `TodoList`)
- `enum` untuk perintah (`Perintah`)
- `Vec<T>` untuk menyimpan daftar tugas
- `String` & `&str`
- `match` untuk parsing/dispatch perintah
- `Result` untuk error handling
- borrowing/mutable borrow (`&self`, `&mut self`)

## Cara menjalankan

```bash
cargo run --bin 11_mini_project
```

Perintah di dalam program:
- `tambah <judul>`
- `list`
- `selesai <id>`
- `hapus <id>`
- `bantu`
- `keluar`

## Bagian yang patut diperhatikan

### 1. Pemisahan tanggung jawab
- `parse_perintah` mengubah teks input menjadi `enum Perintah`
- `TodoList` mengurus data
- `main` mengurus loop interaksi

Ini membuat kode lebih mudah diuji dan dikembangkan.

### 2. `&self` vs `&mut self`
- `tampilkan(&self)` hanya membaca
- `tambah(&mut self)` / `selesaikan(&mut self)` mengubah data

Compiler Rust memaksa kita jujur soal mutasi data.

### 3. Error sebagai nilai
`parse_perintah` dan operasi `selesaikan/hapus` mengembalikan `Result`, bukan panic. Program tetap jalan saat input salah.

## Ide pengembangan (latihan lanjutan)

1. Simpan daftar tugas ke file JSON/teks lalu load saat program mulai.
2. Tambah perintah `cari <kata>`.
3. Tambah field deadline/prioritas.
4. Pisahkan kode ke module (`mod`) dan tambah unit test.
5. Pakai crate seperti `clap` untuk parsing argumen CLI yang lebih serius.

## Pelajaran Rust yang kerasa di project ini

- Compiler membantu mencegah banyak bug (mutability/borrow).
- `enum + match` membuat alur perintah eksplisit dan aman.
- Error handling dengan `Result` membuat kegagalan bisa ditangani rapi.
