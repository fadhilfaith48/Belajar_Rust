# 03 — Fungsi, Statement vs Expression

## Dasar fungsi

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}
```

- Parameter **wajib** punya anotasi tipe.
- Tipe return ditulis dengan `->`.
- Rust tidak mengandalkan "return type inference" untuk signature fungsi publik/umum — ini membuat API jelas.

## Statement vs Expression

Ini konsep penting yang sering mengejutkan pemula Rust.

- **Statement**: melakukan sesuatu, tidak menghasilkan nilai.
  - `let x = 5;` adalah statement.
- **Expression**: menghasilkan nilai.
  - `5 + 3`
  - `tambah(1, 2)`
  - `{ let a = 1; a + 2 }` (blok)
  - `if kondisi { 1 } else { 2 }`

Konsekuensi:
```rust
let y = {
    let a = 10;
    a + 20  // expression terakhir -> jadi nilai y (30)
};
```

Perhatikan **tidak ada titik koma** di `a + 20`. 
Kalau ditambah `;`, itu menjadi statement dan nilainya jadi `()` (unit type).

## Return implisit

Di Rust, fungsi mengembalikan expression terakhir:

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b   // tidak ada ; dan tidak perlu kata `return`
}
```

`return` tetap dipakai untuk **early return**:

```rust
fn cek(x: i32) -> &'static str {
    if x < 0 {
        return "negatif"; // keluar lebih awal
    }
    "non-negatif" // return implisit
}
```

## Unit type `()`

Fungsi yang "tidak mengembalikan apa-apa" sebenarnya mengembalikan `()`:

```rust
fn cetak() {
    println!("hi");
}
// sama dengan: fn cetak() -> () { ... }
```

Mirip konsep `void` di C/Java, tapi `()` adalah tipe yang nyata.

## Kenapa ini berguna?

Karena hampir semuanya expression, kode Rust bisa ringkas:

```rust
let status = if skor >= 75 { "lulus" } else { "remedial" };
```

Tidak perlu operator ternary terpisah seperti `?:`.

## Kesalahan umum pemula

- Menambah `;` di baris terakhir fungsi lalu dapat error "mismatched types" (mengembalikan `()` padahal diminta `i32`).
- Lupa anotasi tipe parameter.
- Mengira `return` wajib seperti di JS/Python (tidak wajib untuk nilai terakhir).

## Latihan

1. Buat fungsi `is_genap(n: i32) -> bool`.
2. Buat fungsi `maks(a: i32, b: i32) -> i32` tanpa pakai `return` eksplisit.
3. Buat fungsi `celsius_ke_fahrenheit(c: f64) -> f64`.
4. Coba tambahkan titik koma pada return implisit lalu baca error compiler-nya.
