# Belajar Rust

Repository untuk belajar bahasa pemrograman Rust (dasar). Materi disusun bertahap, dengan kode contoh yang bisa langsung dijalankan dan catatan konsep terpisah.

## Prasyarat

- Rust sudah terinstall (`rustup`, `cargo`, `rustc`)
- Cek: `cargo --version` dan `rustc --version`

## Cara Menjalankan

Setiap materi adalah binary terpisah di `src/bin/`.

```bash
# Jalankan materi tertentu
cargo run --bin 01_hello
cargo run --bin 02_variabel
# dst...

# Cek semua kode bisa dikompilasi
cargo check

# Jalankan latihan (yang berbentuk test)
cargo test
```

## Peta Belajar

| No | Topik | Kode | Catatan | Fokus khas Rust |
|----|-------|------|---------|-----------------|
| 01 | Hello World & Cargo | `src/bin/01_hello.rs` | `catatan/01-hello-world.md` | `println!` macro, Cargo, toolchain |
| 02 | Variabel & Tipe Data | `src/bin/02_variabel.rs` | `catatan/02-variabel-tipe-data.md` | `let` immutable, `mut`, shadowing |
| 03 | Fungsi | `src/bin/03_fungsi.rs` | `catatan/03-fungsi.md` | expression vs statement, return implisit |
| 04 | Kontrol Alur | `src/bin/04_kontrol_alur.rs` | `catatan/04-kontrol-alur.md` | `if` sebagai expression, `match`, `loop` |
| 05 | Ownership & Borrowing | `src/bin/05_ownership.rs` | `catatan/05-ownership-borrowing.md` | move, borrow, reference, slice |
| 06 | Struct & Method | `src/bin/06_struct.rs` | `catatan/06-struct-method.md` | `struct`, `impl`, method |
| 07 | Enum & Pattern Matching | `src/bin/07_enum.rs` | `catatan/07-enum-pattern-matching.md` | `enum`, `Option<T>`, `match` |
| 08 | Collections | `src/bin/08_collections.rs` | `catatan/08-collections.md` | `Vec`, `String`, `HashMap` |
| 09 | Error Handling | `src/bin/09_error_handling.rs` | `catatan/09-error-handling.md` | `Result`, `?`, `panic!` |
| 10 | Trait & Generics | `src/bin/10_trait_generics.rs` | `catatan/10-trait-generics.md` | trait, generic, bound |
| 11 | Mini Project | `src/bin/11_mini_project.rs` | `catatan/11-mini-project.md` | gabungan semua materi |

## Cara Belajar yang Disarankan

1. Baca catatan di folder `catatan/`
2. Jalankan kode contoh: `cargo run --bin 01_hello`
3. Ubah-ubah kodenya, lihat apa yang terjadi (termasuk error-nya)
4. Kerjakan latihan di folder `latihan/` (soal ada di `tests/latihan_0*.rs`)
5. Cek jawaban di `latihan/solusi/` (setelah coba sendiri)

## Latihan

```bash
# kerjakan soal di tests/latihan_01.rs lalu jalankan:
cargo test --test latihan_01
cargo test --test latihan_02
cargo test --test latihan_03
```

Detail soal ada di `latihan/01-dasar.md`, `latihan/02-ownership-struct.md`, `latihan/03-collections-error.md`.

## Catatan

- Komentar di dalam kode ditulis dalam bahasa Indonesia.
- Karena kamu sudah pernah coding, catatan fokus ke hal yang *berbeda* di Rust dibanding bahasa lain.
- Error compiler Rust sangat membantu — biasakan membacanya.
