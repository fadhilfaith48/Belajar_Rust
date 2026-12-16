# 02 — Variabel, Mutability, Shadowing, dan Tipe Data

## Ide utama Rust di sini

Di banyak bahasa (JS/Python), variabel bisa diubah dan tipe bisa berganti dengan bebas.
Di Rust:
- variabel **immutable by default** (`let`)
- harus pakai `mut` kalau mau diubah
- tipe dicek saat compile time (statically typed)

Ini bukan bikin ribet — ini membuat banyak bug ketahuan lebih awal.

## `let` vs `let mut`

```rust
let x = 5;
// x = 6;      // ERROR: x immutable

let mut y = 5;
y = 6;         // OK
```

Gunakan `mut` hanya saat memang perlu berubah. Compiler bahkan akan memberi warning kalau `mut` tidak terpakai.

## Shadowing

```rust
let spasi = "   ";       // &str
let spasi = spasi.len(); // usize, nama sama
```

Shadowing membuat **variabel baru** dengan nama sama. Bedanya dengan `mut`:
- boleh ganti tipe
- tiap `let` tetap bisa menghasilkan nilai immutable baru
- berguna saat transformasi data bertahap

## Tipe skalar

| Kategori | Contoh | Catatan |
|---|---|---|
| Integer signed | `i8..i128`, `isize` | default `i32` |
| Integer unsigned | `u8..u128`, `usize` | `usize` untuk indeks/ukuran |
| Float | `f32`, `f64` | default `f64` |
| Boolean | `bool` | `true` / `false` |
| Char | `char` | Unicode scalar value, 4 byte, kutip tunggal |

Catatan penting:
- `'a'` adalah `char`, `"a"` adalah string (`&str`). Ini beda tipe.
- Integer overflow: di mode debug akan panic, di release akan wrapping (bisa pakai `checked_*`, `wrapping_*`, `saturating_*` kalau butuh kontrol).

## Tipe compound

### Tuple
```rust
let t: (i32, f64, bool) = (1, 2.0, true);
let (a, b, c) = t;  // destructure
let dua = t.1;       // akses indeks
```

### Array
```rust
let a = [1, 2, 3, 4, 5]; // [i32; 5], ukuran tetap
let nol = [0; 5];        // [0,0,0,0,0]
```

Array ukurannya tetap dan diketahui saat compile. Untuk list dinamis pakai `Vec<T>` (materi 08).

## `const`

```rust
const MAKS: u32 = 100;
```

- Wajib anotasi tipe.
- Nama konvensi: `SCREAMING_SNAKE_CASE`.
- Beda dengan `let`: `const` dievaluasi saat compile time, tidak bisa `mut`.

## Konversi tipe

Rust tidak melakukan konversi numerik implisit.

```rust
let a: i32 = 10;
let b: i64 = a as i64; // eksplisit
```

Ini mencegah bug konversi diam-diam yang sering terjadi di bahasa lain.

## Kesalahan umum pemula

- Lupa `mut` lalu bingung kenapa assignment ditolak.
- Mencampur `char` (`'a'`) dan string (`"a"`).
- Mengira array bisa bertambah panjang seperti list di Python/JS.
- Mengandalkan konversi tipe otomatis (Rust tidak melakukannya).

## Latihan

1. Buat variabel suhu dalam Celsius (`f64`), lalu hitung Fahrenheit. Cetak keduanya.
2. Coba shadowing: mulai dari string `"100"`, ubah jadi angka, lalu jadi angka + 1.
3. Buka komentar assignment ke variabel immutable di contoh, lalu baca error compiler-nya.
