# Latihan 02 — Ownership, Struct, Enum (Materi 05-07)

Jalankan: `cargo test --test latihan_02`

## Soal

### 1. `panjang_kata_pertama`
Terima `&str`, kembalikan panjang (jumlah byte/indeks) kata pertama.
- `"hello world"` -> `5`
- `"rust"` -> `4`
- `"  halo"` (ada spasi depan di contoh ini tidak diuji; asumsikan input normal) 

Gunakan iterasi byte/char atau `split_whitespace()`.

### 2. `Rectangle`
Buat struct:
```rust
struct Rectangle { lebar: u32, tinggi: u32 }
```
Method:
- `luas(&self) -> u32`
- `keliling(&self) -> u32`
- `is_persegi(&self) -> bool`
- `bisa_menampung(&self, other: &Rectangle) -> bool`

### 3. `Lampu` dan `durasi_detik`
Enum `Lampu { Merah, Kuning, Hijau }` dengan method `durasi_detik(&self) -> u32`:
- Merah -> 60
- Kuning -> 5
- Hijau -> 45

### 4. `aman_bagi`
`fn aman_bagi(a: i32, b: i32) -> Option<i32>`
- jika `b == 0` -> `None`
- selain itu -> `Some(a / b)`

## Tips
- Perhatikan ownership: parameter pakai `&str` / `&Rectangle`.
- `match` harus exhaustive.
