// Materi 07: Enum, Option, dan Pattern Matching
// Jalankan: cargo run --bin 07_enum

#[derive(Debug)]
enum Arah {
    Utara,
    Selatan,
    Timur,
    Barat,
}

// Enum bisa menyimpan data di tiap variant.
// Setiap variant bisa punya bentuk data yang berbeda.
#[derive(Debug)]
enum Pesan {
    Keluar,                       // tanpa data
    Pindah { x: i32, y: i32 },    // named fields (mirip struct)
    Tulis(String),                // satu nilai
    Warna(u8, u8, u8),            // tuple
}

// Enum juga bisa punya method.
impl Pesan {
    fn proses(&self) {
        match self {
            Pesan::Keluar => println!("Keluar dari aplikasi."),
            Pesan::Pindah { x, y } => println!("Pindah ke ({x}, {y})."),
            Pesan::Tulis(teks) => println!("Tulis pesan: {teks}"),
            Pesan::Warna(r, g, b) => println!("Set warna RGB({r}, {g}, {b})."),
        }
    }
}

fn main() {
    // =========================================================
    // 1. ENUM DASAR
    // =========================================================
    let arah = Arah::Utara;
    println!("Arah: {:?}", arah);

    // match memaksa kita menangani semua variant (exhaustive).
    let instruksi = match arah {
        Arah::Utara => "maju",
        Arah::Selatan => "mundur",
        Arah::Timur => "kanan",
        Arah::Barat => "kiri",
    };
    println!("Instruksi: {instruksi}");

    // =========================================================
    // 2. ENUM DENGAN DATA
    // =========================================================
    let pesan_pesan = [
        Pesan::Tulis(String::from("Halo Rust")),
        Pesan::Pindah { x: 10, y: 20 },
        Pesan::Warna(255, 128, 0),
        Pesan::Keluar,
    ];

    for p in &pesan_pesan {
        p.proses();
    }

    // =========================================================
    // 3. OPTION<T> (pengganti null)
    // =========================================================
    // Rust tidak punya null. Untuk nilai yang bisa "tidak ada", pakai Option<T>.
    //
    // Definisi di standard library (kurang lebih):
    // enum Option<T> {
    //     Some(T),
    //     None,
    // }

    let ada_angka = Some(42);
    let tidak_ada: Option<i32> = None;
    println!("ada_angka={:?}, tidak_ada={:?}", ada_angka, tidak_ada);

    // Kita HARUS menangani None sebelum memakai nilainya.
    // Ini mencegah bug null pointer / null reference.
    match ada_angka {
        Some(n) => println!("Angkanya: {n}"),
        None => println!("Tidak ada angka"),
    }

    // Contoh praktis: cari elemen.
    let angka = vec![10, 20, 30, 40];
    let dicari = cari_genap_pertama(&angka);
    match dicari {
        Some(n) => println!("Genap pertama: {n}"),
        None => println!("Tidak ada angka genap"),
    }

    // =========================================================
    // 4. IF LET (shorthand untuk satu pola)
    // =========================================================
    // Kalau hanya peduli satu case, `if let` lebih ringkas dari match.
    let config: Option<u32> = Some(8080);
    if let Some(port) = config {
        println!("Server jalan di port {port}");
    }

    // Bisa tambah else.
    let kosong: Option<u32> = None;
    if let Some(port) = kosong {
        println!("Port: {port}");
    } else {
        println!("Port tidak dikonfigurasi, pakai default 3000");
    }

    // =========================================================
    // 5. WHILE LET
    // =========================================================
    let mut tumpukan = vec![1, 2, 3];
    while let Some(atas) = tumpukan.pop() {
        println!("pop: {atas}");
    }
    // loop berhenti saat pop() mengembalikan None

    // =========================================================
    // 6. MATCH LEBIH LANJUT
    // =========================================================
    let titik = (0, 5);
    match titik {
        (0, 0) => println!("di origin"),
        (0, y) => println!("di sumbu Y, y={y}"),
        (x, 0) => println!("di sumbu X, x={x}"),
        (x, y) => println!("di ({x}, {y})"),
    }

    // match guard
    let suhu = Some(35);
    match suhu {
        Some(t) if t > 30 => println!("Panas: {t} derajat"),
        Some(t) => println!("Suhu: {t} derajat"),
        None => println!("Tidak ada data suhu"),
    }
}

fn cari_genap_pertama(data: &[i32]) -> Option<i32> {
    for &n in data {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}
