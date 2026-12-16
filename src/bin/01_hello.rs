// Materi 01: Hello World & Cargo
// Jalankan: cargo run --bin 01_hello

fn main() {
    // println! adalah MACRO (perhatikan tanda seru "!"), bukan fungsi biasa.
    // Macro diproses saat compile dan bisa menerima jumlah argumen yang fleksibel.
    println!("Halo, Rust!");

    // --- Format string ---
    // Posisi argumen bisa dimasukkan dengan {} (placeholder).
    let nama = "Budi";
    let umur = 20;
    println!("Nama: {}, Umur: {}", nama, umur);

    // Named argument juga bisa.
    println!("{nama} sedang belajar {bahasa}.", nama = nama, bahasa = "Rust");

    // Inline formatting (Rust 1.58+): variabel bisa langsung di dalam {}.
    println!("Tahun depan umur {nama} adalah {}.", umur + 1);

    // Debug print: {:?} berguna untuk menampilkan nilai yang tidak punya
    // format tampilan biasa (mis. array, struct). {:#?} versi "pretty".
    let angka = [1, 2, 3, 4, 5];
    println!("Array (debug): {:?}", angka);
    println!("Array (pretty):\n{:#?}", angka);

    // --- Komentar ---
    // Ini komentar satu baris.
    /*
       Ini komentar blok.
       Bisa beberapa baris.
    */
    // Catatan: ada juga doc comment (///) untuk mendokumentasikan item
    // (fungsi/struct/module). Contoh ada di fungsi cetak_pesan() di bawah.

    cetak_pesan();
}

/// Contoh doc comment: fungsi ini mencetak pesan sederhana.
/// Jalankan `cargo doc --open` untuk melihat dokumentasi yang dihasilkan.
fn cetak_pesan() {
    println!("Ini dicetak dari fungsi cetak_pesan().");
}
