# 04 — Kontrol Alur

## `if / else`

```rust
if angka % 2 == 0 {
    println!("genap");
} else {
    println!("ganjil");
}
```

Perbedaan penting dari JS/Python:
- Kondisi **harus `bool`**. Tidak ada coercion truthy/falsy.
  - `if angka {}` → error (angka bukan bool).
- `if` adalah **expression**, bisa mengembalikan nilai:

```rust
let label = if x > 0 { "positif" } else { "non-positif" };
```

Semua cabang harus bertipe sama.

## `loop`

`loop` adalah perulangan tak terbatas.

```rust
let hasil = loop {
    counter += 1;
    if counter == 10 {
        break counter * 2; // break bisa membawa nilai
    }
};
```

Fitur khas Rust:
- `break` bisa mengembalikan nilai.
- **Loop label** (`'outer: loop { ... break 'outer; }`) untuk keluar dari loop bersarang.

## `while`

Standar: jalan selama kondisi true.

```rust
while n > 0 {
    n -= 1;
}
```

## `for`

Cara paling idiomatis untuk iterasi.

```rust
for x in 0..5 { ... }    // 0,1,2,3,4
for x in 0..=5 { ... }   // 0,1,2,3,4,5 (inklusif)
for item in arr { ... }  // iterasi array/collection
for (i, v) in arr.iter().enumerate() { ... }
```

Kenapa `for` lebih disukai daripada indeks manual?
- Lebih aman (tidak ada off-by-one/out-of-bounds).
- Lebih jelas niatnya.
- Compiler bisa mengoptimasi dengan baik.

## `match`

Seperti `switch` tapi lebih ketat dan lebih kuat.

```rust
match nomor {
    1 => println!("satu"),
    2 | 3 => println!("dua atau tiga"),
    4..=10 => println!("range"),
    _ => println!("sisanya"),
}
```

Aturan penting:
- **Exhaustive**: semua kemungkinan harus ditangani. Ini mencegah kasus terlewat.
- `_` adalah wildcard (default).
- Bisa dipakai sebagai expression.
- Mendukung pattern yang kaya (range, multiple pattern, binding) — akan makin terasa saat belajar enum.

## Kesalahan umum pemula

- Menulis `if x = 5 {}` (assignment) — Rust tidak mengizinkan ini seperti C.
- Lupa bahwa `if` sebagai expression butuh tipe cabang yang sama.
- Lupa `_` di `match` saat belum menangani semua kasus.
- Pakai indeks manual `while i < arr.len()` padahal `for` lebih aman.

## Latihan

1. FizzBuzz 1..=20 pakai `for` + `match`/`if`.
2. Hitung faktorial dengan `loop` yang mengembalikan nilai.
3. Pakai `match` untuk mengubah angka bulan (1-12) jadi nama bulan.
4. Coba `if angka {}` dengan integer dan baca error-nya.
