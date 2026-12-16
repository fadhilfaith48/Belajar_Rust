# 05 — Ownership & Borrowing

Ini materi paling penting dan paling "khas Rust". Kalau ini paham, sisanya jauh lebih mudah.

## Masalah yang diselesaikan

Manajemen memori biasanya punya dua pendekatan:
- **Manual** (C/C++): cepat, tapi rawan bug (double free, use-after-free, leak).
- **Garbage collector** (Java/Go/Python/JS): aman, tapi ada biaya runtime.

Rust pakai pendekatan ketiga: **ownership** yang dicek saat compile time.
Hasilnya: aman memori tanpa GC.

## Tiga aturan ownership

1. Setiap nilai punya satu owner.
2. Hanya ada satu owner pada satu waktu.
3. Saat owner keluar scope, nilai di-`drop`.

```rust
{
    let s = String::from("halo");
} // s di-drop di sini
```

## Move

```rust
let s1 = String::from("rust");
let s2 = s1; // MOVE: s1 tidak valid lagi
```

Untuk data heap seperti `String`, assignment/passing ke fungsi memindahkan ownership.
Ini mencegah double free.

## Copy

Tipe sederhana (integer, float, bool, char, tuple yang isinya Copy) di-copy otomatis:

```rust
let x = 5;
let y = x; // copy, x masih valid
```

## Clone

Kalau memang butuh duplikat data heap, lakukan eksplisit:

```rust
let b = a.clone();
```

Ini sengaja dibuat eksplisit karena bisa mahal.

## Borrowing (reference)

Daripada pindah ownership, pinjam dengan `&`:

```rust
fn hitung_panjang(s: &String) -> usize { s.len() }

let s = String::from("halo");
let n = hitung_panjang(&s); // s masih valid
```

### Aturan borrowing

Pada satu waktu, boleh salah satu:
- banyak reference immutable (`&T`), **atau**
- satu reference mutable (`&mut T`)

Tidak boleh keduanya bersamaan. Ini mencegah **data race** saat compile time.

## Slice

Slice adalah reference ke sebagian data:

```rust
let s = String::from("hello world");
let hello = &s[0..5];  // &str
```

`&str` (string slice) adalah bentuk yang sering dipakai di parameter karena lebih fleksibel daripada `&String`.

## Mental model

- `T` = punya
- `&T` = pinjam baca
- `&mut T` = pinjam ubah (eksklusif)

## Kesalahan umum pemula

- Pakai variabel setelah di-move.
- Mencoba membuat dua `&mut` sekaligus.
- Mencampur `&` dan `&mut` pada data yang sama dalam waktu bersamaan.
- Mengembalikan reference ke data lokal (dangling) — compiler akan menolak.
- Overuse `.clone()` untuk "melawan" borrow checker (kadang ok, tapi pahami dulu kenapa error).

## Latihan

1. Buat fungsi `panjang_kata_pertama(s: &str) -> usize`.
2. Buat fungsi yang menerima `&mut Vec<i32>` lalu menambah satu elemen.
3. Sengaja buat error move/borrow, lalu perbaiki dengan 2 cara: borrow dan clone. Rasakan bedanya.
