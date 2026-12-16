// Materi 09: Error Handling (panic!, Result, ?, unwrap/expect)
// Jalankan: cargo run --bin 09_error_handling

use std::fs;
use std::io;

fn main() {
    // =========================================================
    // 1. DUA JENIS ERROR DI RUST
    // =========================================================
    // - Unrecoverable error: bug / kondisi yang tidak bisa dipulihkan -> panic!
    // - Recoverable error: kondisi yang mungkin terjadi -> Result<T, E>

    // =========================================================
    // 2. PANIC!
    // =========================================================
    // panic! menghentikan program. Gunakan untuk bug/invariant yang rusak.
    // Contoh yang akan panic (jangan dibuka tanpa siap):
    // panic!("terjadi kesalahan fatal");
    // let v = vec![1, 2, 3];
    // println!("{}", v[99]); // panic: index out of bounds

    // Di debug build, panic biasanya unwind stack. Bisa juga abort (tergantung config).

    // =========================================================
    // 3. RESULT<T, E>
    // =========================================================
    // enum Result<T, E> { Ok(T), Err(E) }
    // Dipakai untuk operasi yang bisa gagal (I/O, parsing, network, dsb).

    let hasil_parse = "42".parse::<i32>();
    match hasil_parse {
        Ok(n) => println!("Parse berhasil: {n}"),
        Err(e) => println!("Parse gagal: {e}"),
    }

    let gagal_parse = "abc".parse::<i32>();
    match gagal_parse {
        Ok(n) => println!("Parse berhasil: {n}"),
        Err(e) => println!("Parse gagal: {e}"),
    }

    // =========================================================
    // 4. UNWRAP / EXPECT
    // =========================================================
    // unwrap(): ambil nilai Ok, panic kalau Err.
    // expect("pesan"): sama seperti unwrap tapi pesan error lebih jelas.
    // Cocok untuk prototype/contoh; di production, tangani error dengan lebih hati-hati.
    let angka: i32 = "100".parse().expect("harusnya angka valid");
    println!("angka dari expect: {angka}");

    // =========================================================
    // 5. PROPAGASI ERROR DENGAN ?
    // =========================================================
    // Operator `?`:
    // - jika Ok(v) -> ambil v
    // - jika Err(e) -> return Err(e) dari fungsi saat ini
    //
    // Bisa dipakai di fungsi yang return Result (atau Option).

    match baca_username_dari_file("contoh_tidak_ada.txt") {
        Ok(nama) => println!("Username: {nama}"),
        Err(e) => println!("Gagal baca username: {e}"),
    }

    // Contoh sukses dengan file sementara (kita buat lalu baca).
    let path = "_contoh_username.txt";
    let _ = fs::write(path, "rustacean\n");
    match baca_username_dari_file(path) {
        Ok(nama) => println!("Username dari file: {nama}"),
        Err(e) => println!("Gagal baca username: {e}"),
    }
    let _ = fs::remove_file(path);

    // =========================================================
    // 6. MENGUBAH ERROR / FUNGSI SENDIRI YANG RETURN RESULT
    // =========================================================
    match bagi(10.0, 2.0) {
        Ok(hasil) => println!("10 / 2 = {hasil}"),
        Err(e) => println!("Error: {e}"),
    }

    match bagi(10.0, 0.0) {
        Ok(hasil) => println!("hasil = {hasil}"),
        Err(e) => println!("Error: {e}"),
    }

    // =========================================================
    // 7. BERBAGAI CARA MENANGANI RESULT
    // =========================================================
    let ok: Result<i32, &str> = Ok(5);
    let err: Result<i32, &str> = Err("ups");

    println!("unwrap_or: {}", err.unwrap_or(0));
    println!("unwrap_or_else: {}", err.unwrap_or_else(|_| 99));
    println!("map Ok: {:?}", ok.map(|n| n * 2));
    println!("map Err: {:?}", err.map(|n| n * 2));

    // if let untuk kasus sukses saja
    if let Ok(v) = ok {
        println!("if let Ok: {v}");
    }

    // main() juga bisa return Result (berguna untuk program CLI).
    // Contoh signature: fn main() -> Result<(), Box<dyn std::error::Error>> { ... Ok(()) }
}

fn baca_username_dari_file(path: &str) -> Result<String, io::Error> {
    // Versi panjang (tanpa ?):
    // let file_result = fs::read_to_string(path);
    // let mut isi = match file_result {
    //     Ok(s) => s,
    //     Err(e) => return Err(e),
    // };

    // Versi ringkas dengan ?:
    let mut isi = fs::read_to_string(path)?; // kalau error, langsung return Err
    // rapikan newline di akhir
    if isi.ends_with('\n') {
        isi.pop();
        if isi.ends_with('\r') {
            isi.pop();
        }
    }
    Ok(isi)
}

fn bagi(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("tidak bisa membagi dengan nol"))
    } else {
        Ok(a / b)
    }
}
