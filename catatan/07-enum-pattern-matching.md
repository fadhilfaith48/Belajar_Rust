# 07 — Enum, Option, dan Pattern Matching

## Enum

Enum di Rust lebih kuat dari enum di banyak bahasa: tiap variant bisa membawa data.

```rust
enum Pesan {
    Keluar,
    Pindah { x: i32, y: i32 },
    Tulis(String),
    Warna(u8, u8, u8),
}
```

Ini mirip "algebraic data type" / tagged union.

## `match`

`match` mencocokkan pola dan **harus exhaustive**.

```rust
match arah {
    Arah::Utara => "maju",
    Arah::Selatan => "mundur",
    Arah::Timur => "kanan",
    Arah::Barat => "kiri",
}
```

Kalau ada variant yang belum ditangani, compiler akan error. Ini sangat membantu saat kode berkembang.

## `Option<T>`

Rust tidak punya `null`. Nilai yang mungkin kosong direpresentasikan dengan:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Contoh:
```rust
fn cari(...) -> Option<i32>
```

Pemanggil wajib menangani kasus `None`. Ini menghilangkan kelas bug "null pointer" yang umum.

## `if let` dan `while let`

Saat hanya peduli satu pola:

```rust
if let Some(port) = config {
    println!("{port}");
}

while let Some(item) = stack.pop() {
    println!("{item}");
}
```

Lebih ringkas dari `match` dengan `_ => {}`.

## Pola yang berguna

- Multiple: `1 | 2 | 3`
- Range: `1..=10`
- Destructure tuple/struct: `(x, y)`, `Pesan::Pindah { x, y }`
- Binding: `n @ 1..=5`
- Guard: `Some(t) if t > 30`

## Kesalahan umum pemula

- Mencoba memakai nilai `Option` langsung tanpa `match`/`if let`/`unwrap`.
- Lupa menangani `None`.
- Pakai `unwrap()` di mana-mana (boleh untuk prototype, tapi pahami risikonya).

## Latihan

1. Buat enum `LampuLaluLintas { Merah, Kuning, Hijau }` dengan method `durasi_detik(&self) -> u32`.
2. Buat fungsi `aman_bagi(a: i32, b: i32) -> Option<i32>` (return `None` kalau `b == 0`).
3. Pakai `match` untuk mengekstrak nilai dari `Option<String>`.
