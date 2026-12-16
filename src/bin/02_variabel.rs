// Materi 02: Variabel, Mutability, Shadowing, dan Tipe Data
// Jalankan: cargo run --bin 02_variabel

fn main() {
    // =========================================================
    // 1. VARIABEL SECARA DEFAULT IMMUTABLE (tidak bisa diubah)
    // =========================================================
    let nama = "Rani";
    println!("Nama: {nama}");

    // Baris di bawah ini akan ERROR kalau dibuka:
    // nama = "Sinta";
    // Di Rust, immutability adalah default. Ini membantu mencegah bug.

    // Untuk membuat variabel bisa diubah, pakai `mut`.
    let mut skor = 0;
    println!("Skor awal: {skor}");
    skor = 10;
    skor += 5;
    println!("Skor sekarang: {skor}");

    // =========================================================
    // 2. SHADOWING (mendefinisikan ulang nama yang sama)
    // =========================================================
    // Shadowing BERBEDA dengan mut.
    // - shadowing: membuat variabel baru dengan nama sama (bisa ganti tipe).
    // - mut: variabel sama, nilainya berubah, tapi tipenya tetap.
    let spasi = "   ";           // tipe &str
    let spasi = spasi.len();     // tipe usize (nama sama, tipe beda) -> OK
    println!("Jumlah spasi: {spasi}");

    // Bandingkan dengan mut (ini akan ERROR kalau dibuka):
    // let mut spasi2 = "   ";
    // spasi2 = spasi2.len(); // ERROR: tidak bisa ganti tipe &str jadi usize

    // =========================================================
    // 3. TIPE DATA SKALAR
    // =========================================================

    // -- Integer --
    // Signed: i8, i16, i32, i64, i128, isize
    // Unsigned: u8, u16, u32, u64, u128, usize
    // Default integer adalah i32.
    let a: i32 = -42;
    let b: u64 = 100;
    let c = 1_000_000; // underscore untuk keterbacaan, tetap i32
    let hex = 0xff;    // heksadesimal
    let biner = 0b1010_1010;
    println!("a={a}, b={b}, c={c}, hex={hex}, biner={biner}");

    // -- Float --
    // f32 dan f64. Default f64.
    let x = 3.14;        // f64
    let y: f32 = 2.5;
    println!("x={x}, y={y}");

    // -- Boolean --
    let lulus = true;
    let gagal: bool = false; // anotasi tipe opsional
    println!("lulus={lulus}, gagal={gagal}");

    // -- Char --
    // char adalah Unicode scalar value (4 byte), pakai kutip tunggal.
    // Berbeda dengan string yang pakai kutip ganda.
    let huruf = 'R';
    let emoji = '🦀';
    println!("huruf={huruf}, emoji={emoji}");

    // =========================================================
    // 4. TIPE DATA COMPOUND
    // =========================================================

    // -- Tuple --
    // Ukuran tetap, bisa berisi tipe berbeda.
    let user: (&str, i32, bool) = ("Andi", 25, true);
    // Akses dengan destructuring:
    let (nama_user, umur_user, aktif) = user;
    println!("User: {nama_user}, {umur_user}, aktif={aktif}");
    // Atau akses dengan indeks titik:
    println!("Umur lewat indeks: {}", user.1);

    // -- Array --
    // Ukuran tetap, SEMUA elemen tipenya sama. Disimpan di stack.
    // (Kalau butuh ukuran dinamis, pakai Vec — nanti di materi collections)
    let hari = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat"];
    println!("Hari pertama: {}", hari[0]);
    println!("Panjang array: {}", hari.len());

    // Array dengan tipe dan panjang eksplisit:
    let nol: [i32; 5] = [0; 5]; // [0, 0, 0, 0, 0]
    println!("Array nol: {:?}", nol);

    // =========================================================
    // 5. KONSTANTA
    // =========================================================
    // - pakai `const`, HARUS ada anotasi tipe
    // - bisa dideklarasikan di scope mana pun (termasuk global)
    // - dievaluasi saat compile time
    const MAKS_PERCOBAAN: u32 = 3;
    println!("Maks percobaan: {MAKS_PERCOBAAN}");

    // =========================================================
    // 6. TYPE INFERENCE & ANOTASI
    // =========================================================
    // Rust bisa menebak tipe (inference), tapi kadang kita perlu anotasi.
    let tebakan: i32 = "42".parse().expect("Bukan angka!");
    println!("Tebakan: {tebakan}");

    // Konversi tipe numerik eksplisit dengan `as` (hati-hati dengan overflow/truncation).
    let nilai_float = 9.7_f64;
    let nilai_int = nilai_float as i32; // dipotong, bukan dibulatkan -> 9
    println!("float={nilai_float}, jadi int={nilai_int}");
}
