// Materi 08: Collections (Vec, String, HashMap)
// Jalankan: cargo run --bin 08_collections

use std::collections::HashMap;

fn main() {
    // =========================================================
    // 1. VEC<T> (list dinamis)
    // =========================================================
    // Vec menyimpan elemen dengan tipe sama, ukurannya bisa bertambah/berkurang.
    let mut angka: Vec<i32> = Vec::new();
    angka.push(10);
    angka.push(20);
    angka.push(30);
    println!("Vec: {:?}", angka);

    // Macro vec! untuk inisialisasi cepat.
    let mut buah = vec!["apel", "jeruk", "mangga"];
    println!("Buah: {:?}", buah);

    // Akses elemen: dua cara
    // (1) indexing -> panic kalau index di luar batas
    let pertama = &buah[0];
    println!("Pertama: {pertama}");

    // (2) get() -> mengembalikan Option<&T>, lebih aman
    match buah.get(10) {
        Some(v) => println!("Index 10: {v}"),
        None => println!("Index 10 tidak ada"),
    }

    // Iterasi
    for b in &buah {
        println!("buah: {b}");
    }

    // Iterasi mutable
    let mut nilai = vec![1, 2, 3];
    for n in &mut nilai {
        *n *= 10; // dereference lalu ubah
    }
    println!("Nilai setelah dikali 10: {:?}", nilai);

    // Pop mengembalikan Option<T>
    let terakhir = buah.pop();
    println!("Pop: {:?}, sisa: {:?}", terakhir, buah);

    // Vec bisa menyimpan enum untuk "tipe campuran" yang terkontrol.
    #[derive(Debug)]
    enum Cell {
        Int(i32),
        Teks(String),
    }
    let baris = vec![Cell::Int(42), Cell::Teks(String::from("halo"))];
    println!("Baris campuran (debug): {:?}", baris);
    for item in &baris {
        match item {
            Cell::Int(n) => println!("  cell int: {n}"),
            Cell::Teks(s) => println!("  cell teks: {s}"),
        }
    }

    // =========================================================
    // 2. STRING
    // =========================================================
    // Rust punya dua tipe string utama:
    // - &str  : string slice, referensi ke data string (sering literal)
    // - String: string yang dimiliki (owned), growable, di heap
    let s_literal: &str = "halo"; // &str
    let mut s = String::from("halo"); // String
    s.push_str(", dunia");
    s.push('!'); // push satu char
    println!("{s_literal} -> {s}");

    // Konkatenasi
    let s1 = String::from("Belajar ");
    let s2 = String::from("Rust");
    let s3 = s1 + &s2; // s1 di-move ke sini, s2 dipinjam
    // println!("{s1}"); // ERROR: s1 sudah move
    println!("Gabung: {s3}");

    // format! tidak mengambil ownership
    let a = String::from("tic");
    let b = String::from("tac");
    let c = String::from("toe");
    let gabung = format!("{a}-{b}-{c}");
    println!("{gabung} (a masih bisa dipakai: {a})");

    // Indexing String dengan s[0] TIDAK diizinkan.
    // Alasannya: String adalah UTF-8, satu "karakter" bisa lebih dari 1 byte.
    let halo = String::from("Halo");
    let cyr = String::from("Привет"); // tiap char Cyrillic 2 byte
    println!("len Halo (byte): {}", halo.len());
    println!("len Привет (byte): {}", cyr.len());

    // Cara iterasi yang benar:
    print!("Chars Привет: ");
    for ch in cyr.chars() {
        print!("[{ch}] ");
    }
    println!();

    // Slice string harus hati-hati di batas karakter.
    let potong = &halo[0..2]; // "Ha" (aman karena ASCII)
    println!("Potong: {potong}");
    // &cyr[0..1] akan panic karena memotong di tengah karakter UTF-8.

    // =========================================================
    // 3. HASHMAP<K, V>
    // =========================================================
    let mut skor: HashMap<String, i32> = HashMap::new();
    skor.insert(String::from("Biru"), 10);
    skor.insert(String::from("Merah"), 50);
    println!("Skor: {:?}", skor);

    // Akses dengan get() -> Option<&V>
    let tim = String::from("Biru");
    if let Some(nilai_tim) = skor.get(&tim) {
        println!("Skor {tim}: {nilai_tim}");
    }

    // Iterasi
    for (k, v) in &skor {
        println!("{k}: {v}");
    }

    // Overwrite
    skor.insert(String::from("Biru"), 25);
    println!("Biru setelah overwrite: {:?}", skor.get("Biru"));

    // Insert hanya jika belum ada
    skor.entry(String::from("Biru")).or_insert(100); // tidak berubah
    skor.entry(String::from("Kuning")).or_insert(100); // masuk
    println!("Setelah entry/or_insert: {:?}", skor);

    // Pola umum: hitung frekuensi kata
    let teks = "halo dunia halo rust dunia halo";
    let mut frekuensi: HashMap<&str, i32> = HashMap::new();
    for kata in teks.split_whitespace() {
        let count = frekuensi.entry(kata).or_insert(0);
        *count += 1;
    }
    println!("Frekuensi kata: {:?}", frekuensi);
}
