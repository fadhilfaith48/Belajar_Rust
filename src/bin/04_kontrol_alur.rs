// Materi 04: Kontrol Alur (if, loop, while, for, match)
// Jalankan: cargo run --bin 04_kontrol_alur

fn main() {
    // =========================================================
    // 1. IF / ELSE
    // =========================================================
    let angka = 7;

    // Kondisi HARUS bool. Tidak ada truthy/falsy seperti JS/Python.
    // `if angka { ... }` akan ERROR.
    if angka % 2 == 0 {
        println!("{angka} adalah genap");
    } else {
        println!("{angka} adalah ganjil");
    }

    // if adalah EXPRESSION, jadi bisa dipakai untuk assignment.
    let label = if angka > 0 { "positif" } else { "non-positif" };
    println!("Label: {label}");

    // Catatan: kedua cabang harus menghasilkan tipe yang sama.
    // let x = if true { 5 } else { "lima" }; // ERROR: tipe beda

    // =========================================================
    // 2. LOOP (perulangan tak terbatas)
    // =========================================================
    let mut counter = 0;

    // `loop` bisa mengembalikan nilai dengan `break nilai`.
    let hasil = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2; // keluar loop dan mengembalikan 10
        }
    };
    println!("Hasil loop: {hasil}");

    // Loop label: berguna saat loop bersarang.
    let mut i = 0;
    'outer: loop {
        i += 1;
        let mut j = 0;
        loop {
            j += 1;
            if i == 2 && j == 3 {
                println!("Break outer saat i={i}, j={j}");
                break 'outer;
            }
            if j == 3 {
                break; // break loop dalam saja
            }
        }
    }

    // =========================================================
    // 3. WHILE
    // =========================================================
    let mut n = 3;
    while n > 0 {
        println!("n = {n}");
        n -= 1;
    }
    println!("Liftoff!");

    // =========================================================
    // 4. FOR
    // =========================================================
    // for adalah cara paling idiomatis untuk iterasi di Rust.

    let arr = [10, 20, 30, 40];
    for nilai in arr {
        println!("elemen: {nilai}");
    }

    // Range: 1..4 artinya 1,2,3 (4 tidak ikut). 1..=4 artinya 1..4 termasuk 4.
    for x in 1..4 {
        println!("range 1..4: {x}");
    }
    for x in 1..=4 {
        println!("range 1..=4: {x}");
    }

    // enumerate() memberi (index, value)
    let buah = ["apel", "jeruk", "mangga"];
    for (idx, nama) in buah.iter().enumerate() {
        println!("{idx}: {nama}");
    }

    // (rev) untuk mundur
    for detik in (1..=3).rev() {
        println!("mundur: {detik}");
    }

    // =========================================================
    // 5. MATCH (dasar)
    // =========================================================
    // match mirip switch, tapi jauh lebih kuat (pattern matching).
    // match harus EXHAUSTIVE: semua kemungkinan harus ditangani.
    let nomor = 3;
    match nomor {
        1 => println!("satu"),
        2 | 3 => println!("dua atau tiga"), // beberapa pola
        4..=10 => println!("antara 4 sampai 10"),
        _ => println!("lainnya"), // wildcard, menangkap sisanya
    }

    // match juga expression.
    let deskripsi = match nomor {
        1 => "satu",
        2 | 3 => "dua/tiga",
        _ => "lainnya",
    };
    println!("deskripsi: {deskripsi}");

    // Contoh match yang mengikat nilai (binding) dengan @
    let nilai = 7;
    match nilai {
        n @ 1..=5 => println!("{n} termasuk kecil"),
        n @ 6..=10 => println!("{n} termasuk sedang"),
        n => println!("{n} di luar range yang diharapkan"),
    }
}
