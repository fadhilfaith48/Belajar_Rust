# 08 — Collections

Tiga collection paling umum di Rust:

## `Vec<T>`
List dinamis (seperti array/list di bahasa lain), semua elemen bertipe sama.

```rust
let mut v: Vec<i32> = Vec::new();
v.push(1);
let v2 = vec![1, 2, 3];
```

Akses:
- `&v[i]` — panic jika out of bounds.
- `v.get(i)` — mengembalikan `Option<&T>` (aman).

Ownership note: meminjam elemen dari vec (`&v[0]`) bisa bentrok dengan `push` (karena push mungkin realokasi). Compiler akan menjaga ini.

## `String`
`String` adalah teks UTF-8 yang dimiliki (owned, growable). `&str` adalah slice string.

```rust
let s = String::from("halo");
let lit: &str = "halo";
```

Hal penting:
- Tidak bisa di-index dengan `s[0]` karena UTF-8 (panjang byte != jumlah karakter).
- Gunakan `s.chars()` untuk karakter, `s.bytes()` untuk byte.
- `+` mengambil ownership string kiri; `format!()` tidak.

## `HashMap<K, V>`
Key-value map. Perlu `use std::collections::HashMap;`.

```rust
let mut skor = HashMap::new();
skor.insert(String::from("Biru"), 10);
```

Akses: `skor.get("Biru")` -> `Option<&V>`.

Pola berguna:
```rust
*map.entry(kata).or_insert(0) += 1; // hitung frekuensi
```

Untuk tipe yang meng-implement `Copy` (mis. `i32`), nilai di-copy ke map. Untuk `String`, ownership pindah ke map.

## Kesalahan umum pemula

- Indexing Vec di luar batas.
- Mengira `String` bisa di-index per karakter.
- Lupa `use std::collections::HashMap;`.
- Bingung kapan `String` di-move ke dalam collection.

## Latihan

1. Buat `Vec<i32>` lalu hitung jumlah dan rata-ratanya.
2. Buat fungsi yang menerima `&[i32]` dan mengembalikan `Option<i32>` nilai terbesar.
3. Hitung frekuensi kata dari sebuah kalimat pakai `HashMap`.
