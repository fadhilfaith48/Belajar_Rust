# 01 — Hello World & Cargo

## Tujuan
- Menjalankan program Rust pertama
- Mengenal peran `cargo` dan struktur project
- Paham dasar `println!` dan komentar

## Cargo: build tool + package manager

Di Rust, hampir semua project dikelola dengan Cargo.

Perintah penting:
```bash
cargo new nama_project   # buat project baru
cargo run                # compile + jalankan
cargo run --bin 01_hello # jalankan binary tertentu (di project ini)
cargo check              # cek error compile tanpa menghasilkan binary (cepat)
cargo build              # compile (debug)
cargo build --release    # compile dengan optimasi
cargo fmt                # format kode
cargo clippy             # linter (saran perbaikan)
```

Di repo ini kita pakai **satu crate** dengan banyak binary di `src/bin/`.
Itu kenapa kita menjalankan dengan `cargo run --bin 01_hello`.

## Anatomi program

```rust
fn main() {
    println!("Halo, Rust!");
}
```

- `fn main()` adalah titik masuk program (seperti `main` di C/Java/Go).
- `println!` punya tanda seru `!` karena ini **macro**, bukan fungsi biasa.
  - Macro diekspansi saat compile.
  - Makanya `println!` bisa menerima format string dengan jumlah argumen variatif.

## Format output

```rust
println!("Nama: {}, Umur: {}", nama, umur); // positional
println!("{nama} belajar {bahasa}");          // inline (langsung pakai variabel)
println!("Debug: {:?}", [1, 2, 3]);            // debug formatting
println!("Pretty:\n{:#?}", [1, 2, 3]);         // pretty debug
```

- `{}` = format `Display` (tampilan ramah manusia)
- `{:?}` = format `Debug` (tampilan untuk debugging, hampir semua tipe mendukung ini)

## Komentar

```rust
// satu baris
/* blok */
/// doc comment (mendokumentasikan item di bawahnya)
//! doc comment (mendokumentasikan module/crate tempatnya berada)
```

## Perbandingan singkat dengan bahasa lain

- Tidak ada runtime/VM seperti Java/Python; hasil compile adalah binary native.
- `println!` macro (bukan fungsi) — konsep macro di Rust jauh lebih kuat dari "macro" C.
- Cargo menggabungkan peran yang biasanya terpisah (npm/pip + build tool + runner).

## Kesalahan umum pemula

- Lupa tanda `!` pada `println` → error "expected function".
- Lupa titik koma `;` di akhir statement.
- Mengira `cargo run` harus dipanggil di dalam `src/bin/` — harus di root project (tempat `Cargo.toml`).

## Latihan

1. Ubah program supaya mencetak nama, bahasa favorit, dan alasan belajar Rust.
2. Coba cetak array/tuple dengan `{}` (bukan `{:?}`) dan baca pesan error-nya.
3. Jalankan `cargo fmt` lalu lihat apakah format kode berubah.
