# 10 — Trait & Generics (Dasar)

## Generics

Generics membuat kode bisa bekerja untuk banyak tipe.

```rust
fn terbesar<T: PartialOrd + Copy>(list: &[T]) -> T { ... }
```

- `T` adalah type parameter.
- Tanpa bound, kemampuan `T` sangat terbatas. Karena itu kita tambahkan bound seperti `PartialOrd + Copy`.

## Trait

Trait mendefinisikan perilaku yang bisa diimplementasikan tipe.

```rust
trait Ringkas {
    fn ringkas(&self) -> String;
}

impl Ringkas for Artikel {
    fn ringkas(&self) -> String { ... }
}
```

Mirip interface di bahasa lain, tapi:
- bisa punya default method
- bisa diimplementasikan untuk tipe yang kamu definisikan (dengan aturan orphan rule)

## Trait bound

Untuk menerima "tipe apa pun yang punya perilaku ini":

```rust
fn tampilkan(item: &impl Ringkas) { ... }
// atau
fn tampilkan<T: Ringkas>(item: &T) { ... }
```

Beberapa bound:
```rust
fn f<T: Ringkas + Display>(x: &T) { ... }
```

`where` clause membantu saat bound panjang.

## `impl Trait` sebagai return

```rust
fn buat() -> impl Ringkas { ... }
```

Artinya: mengembalikan "suatu tipe yang implement Ringkas" (tipe konkretnya disembunyikan dari pemanggil). Berguna untuk menyederhanakan signature.

## Kenapa ini penting di Rust?

Banyak API Rust dibangun di atas trait:
- `Display`, `Debug`
- `Iterator`
- `Clone`, `Copy`
- `From` / `Into`

Memahami trait membuat kamu bisa membaca dokumentasi dan error compiler dengan lebih mudah.

## Kesalahan umum pemula

- Lupa menambahkan trait bound saat generic butuh operasi tertentu (`>`, copy, print, dll).
- Bingung kapan pakai `impl Trait` vs generic type parameter.
- Terlalu cepat pakai generic padahal tipe konkret sudah cukup.

## Latihan

1. Buat trait `Luas` dengan method `luas(&self) -> f64`, implement untuk `Rectangle` dan `Circle`.
2. Buat fungsi generic yang mencetak item apa pun yang implement `Display`.
3. Tambahkan default method di trait.
