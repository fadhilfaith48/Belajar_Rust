# 06 — Struct & Method

## Struct

Struct adalah cara membuat tipe data sendiri dengan field bernama.

```rust
struct User {
    username: String,
    email: String,
    aktif: bool,
}
```

Membuat instance:
```rust
let user = User {
    username: String::from("andi"),
    email: String::from("andi@example.com"),
    aktif: true,
};
```

Catatan:
- Mutability berlaku untuk seluruh instance (`let mut user = ...`), bukan per-field.
- Field init shorthand: `User { username, email, aktif: true }` jika nama variabel sama.
- Struct update syntax: `User { email: String::from("x"), ..user_lama }`.
  - Hati-hati: field yang di-move dari instance lama membuat instance lama (sebagian) tidak bisa dipakai.

## Tuple struct

```rust
struct Point(i32, i32);
let p = Point(10, 20);
println!("{}", p.0);
```

Berguna saat kamu butuh nama tipe baru tapi field-nya sederhana.

## Method dengan `impl`

```rust
impl Rectangle {
    fn luas(&self) -> u32 {
        self.lebar * self.tinggi
    }
}
```

- `&self` = pinjam instance secara immutable (paling umum).
- `&mut self` = pinjam mutable (kalau method mengubah instance).
- `self` = mengambil ownership (jarang, biasanya untuk transformasi).

## Associated function

Fungsi di dalam `impl` yang tidak menerima `self`:

```rust
impl Rectangle {
    fn persegi(sisi: u32) -> Self {
        Self { lebar: sisi, tinggi: sisi }
    }
}

let k = Rectangle::persegi(10);
```

Dipanggil dengan `::`. Konvensi umum: `new`, atau nama deskriptif seperti `persegi`.

## `#[derive(Debug)]`

```rust
#[derive(Debug)]
struct User { ... }
println!("{:?}", user);
```

`derive` meminta compiler menghasilkan implementasi trait secara otomatis. `Debug` sangat berguna saat belajar/debugging.

## Perbandingan dengan bahasa lain

- Mirip `struct` di C/Go, mirip data class/record.
- Tidak ada inheritance antar struct (Rust pakai trait untuk polimorfisme).
- Method dipisah di blok `impl`, bukan di dalam body struct.

## Kesalahan umum pemula

- Lupa `mut` saat ingin mengubah field.
- Bingung `self` vs `&self` vs `&mut self`.
- Mengira bisa set mutable per-field.
- Lupa `#[derive(Debug)]` lalu bingung kenapa tidak bisa di-print.

## Latihan

1. Buat struct `Buku { judul, penulis, halaman }` dan method `ringkasan(&self) -> String`.
2. Tambah method `is_tebal(&self) -> bool` (misal > 300 halaman).
3. Buat associated function `Buku::baru(...)`.
