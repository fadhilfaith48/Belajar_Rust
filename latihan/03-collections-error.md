# Latihan 03 — Collections, Error, Trait/Generics (Materi 08-10)

Jalankan: `cargo test --test latihan_03`

## Soal

### 1. `jumlah_genap`
Terima slice `&[i32]`, kembalikan jumlah semua angka genap.
- `[1,2,3,4,5,6]` -> `12`

### 2. `nilai_terbesar`
Terima `&[i32]`, kembalikan `Option<i32>` nilai terbesar.
- `[]` -> `None`
- `[3, 10, 2]` -> `Some(10)`

### 3. `frekuensi_kata`
Terima `&str`, kembalikan `HashMap<String, usize>` berisi jumlah kemunculan tiap kata (dipisah whitespace).
- `"halo dunia halo"` -> {"halo": 2, "dunia": 1}

### 4. `parse_umur`
`fn parse_umur(s: &str) -> Result<u32, String>`
- jika bukan angka -> `Err("bukan angka".to_string())`
- jika angka > 150 -> `Err("umur tidak realistis".to_string())`
- selain itu -> `Ok(umur)`

### 5. `terbesar_generic`
Buat fungsi generic:
`fn terbesar_generic<T: PartialOrd + Copy>(list: &[T]) -> Option<T>`
- kosong -> `None`
- selain itu -> `Some(nilai terbesar)`

## Tips
- `HashMap` perlu `use std::collections::HashMap;`
- Untuk `entry` API: `*map.entry(k).or_insert(0) += 1;`
- `parse::<u32>()` mengembalikan `Result`.
