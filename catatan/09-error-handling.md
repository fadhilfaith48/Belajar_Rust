# 09 — Error Handling

## Dua kategori error

- **Unrecoverable**: bug/invariant rusak -> `panic!`
- **Recoverable**: error yang wajar terjadi (file tidak ada, input salah) -> `Result<T, E>`

Rust tidak pakai exception seperti Java/Python/JS. Error recoverable dikembalikan sebagai nilai.

## `panic!`

```rust
panic!("sesuatu yang fatal");
```

Gunakan saat program memang tidak bisa lanjut dengan aman. Untuk kasus biasa, lebih baik `Result`.

## `Result<T, E>`

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Contoh:
```rust
let n: Result<i32, _> = "42".parse();
match n {
    Ok(v) => println!("{v}"),
    Err(e) => println!("{e}"),
}
```

## `unwrap` dan `expect`

- `unwrap()` -> ambil `Ok`, panic jika `Err`.
- `expect("pesan")` -> sama, tapi pesan lebih jelas.

Bagus untuk contoh/prototype/tests. Untuk kode produksi, tangani error secara eksplisit.

## Operator `?`

`?` adalah cara singkat propagasi error:

```rust
fn baca(path: &str) -> Result<String, std::io::Error> {
    let isi = std::fs::read_to_string(path)?; // return Err otomatis jika gagal
    Ok(isi)
}
```

Aturan: `?` hanya bisa dipakai di fungsi yang return type-nya kompatibel (`Result`/`Option`).

## Helper yang sering dipakai

- `unwrap_or(default)`
- `unwrap_or_else(|| ...)`
- `map(...)`
- `and_then(...)`

## Kesalahan umum pemula

- Memanggil `unwrap()` di semua tempat lalu program gampang panic.
- Lupa bahwa `?` butuh return type `Result`/`Option`.
- Mencampur tipe error yang berbeda tanpa konversi (nanti bisa pakai `Box<dyn Error>` atau tipe error sendiri).

## Latihan

1. Buat fungsi `parse_umur(s: &str) -> Result<u32, String>`.
2. Buat fungsi yang membaca file dan mengembalikan jumlah baris (`Result<usize, io::Error>`).
3. Ganti satu `match` manual menjadi operator `?`.
