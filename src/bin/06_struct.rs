// Materi 06: Struct dan Method
// Jalankan: cargo run --bin 06_struct

// Struct: cara mendefinisikan tipe data buatan sendiri.
// Mirip class/record di bahasa lain, tapi tanpa inheritance.
#[derive(Debug)] // supaya bisa dicetak dengan {:?}
struct User {
    username: String,
    email: String,
    umur: u32,
    aktif: bool,
}

// Tuple struct: struct tanpa nama field (berguna untuk tipe baru yang ringan).
#[derive(Debug)]
struct Point(i32, i32);

// Unit-like struct (tanpa field), kadang berguna untuk trait.
struct Marker;

fn main() {
    // =========================================================
    // 1. MEMBUAT INSTANCE
    // =========================================================
    let user1 = User {
        email: String::from("andi@example.com"),
        username: String::from("andi"),
        aktif: true,
        umur: 25,
    };

    // Akses field dengan dot.
    println!(
        "User: {}, email: {}, aktif: {}",
        user1.username, user1.email, user1.aktif
    );
    println!("Debug user1: {:?}", user1);

    // Untuk mengubah field, seluruh instance harus `mut`.
    // Rust tidak mengizinkan hanya sebagian field mutable.
    let mut user2 = User {
        username: String::from("budi"),
        email: String::from("budi@example.com"),
        umur: 30,
        aktif: true,
    };
    user2.umur = 31;
    println!("Umur user2 sekarang: {}", user2.umur);

    // =========================================================
    // 2. FIELD INIT SHORTHAND
    // =========================================================
    let username = String::from("citra");
    let email = String::from("citra@example.com");
    let user3 = buat_user(username, email);
    println!("User3: {:?}", user3);

    // =========================================================
    // 3. STRUCT UPDATE SYNTAX
    // =========================================================
    // Membuat instance baru dari instance lama.
    let user4 = User {
        email: String::from("baru@example.com"),
        ..user3 // sisanya ambil dari user3
    };
    println!("User4: {:?}", user4);
    // PERHATIAN: karena `username` (String) dipindah dari user3 ke user4,
    // user3 tidak bisa dipakai lagi secara utuh.
    // Field yang Copy (umur, aktif) akan di-copy, bukan move.
    // println!("{:?}", user3); // ERROR: user3 sebagian sudah di-move
    println!("user3.umur masih bisa dipakai: {}", user3.umur);

    // =========================================================
    // 4. TUPLE STRUCT
    // =========================================================
    let p = Point(10, 20);
    println!("Point: ({}, {})", p.0, p.1);
    println!("Debug point: {:?}", p);

    let _m = Marker;

    // =========================================================
    // 5. METHOD (impl)
    // =========================================================
    let rect = Rectangle {
        lebar: 30,
        tinggi: 50,
    };

    println!("rect: {:?}", rect);
    println!("Luas: {}", rect.luas());
    println!("Keliling: {}", rect.keliling());
    println!("Apakah persegi? {}", rect.is_persegi());

    // Method dengan parameter tambahan.
    let rect2 = Rectangle { lebar: 10, tinggi: 20 };
    println!("rect bisa menampung rect2? {}", rect.bisa_menampung(&rect2));

    // =========================================================
    // 6. ASSOCIATED FUNCTION (tanpa self)
    // =========================================================
    // Dipanggil dengan `::`, bukan `.`. Sering dipakai sebagai constructor.
    let kotak = Rectangle::persegi(25);
    println!("Kotak: {:?}, luas={}", kotak, kotak.luas());
}

fn buat_user(username: String, email: String) -> User {
    // Field init shorthand: karena nama parameter sama dengan nama field.
    User {
        username,
        email,
        umur: 18,
        aktif: true,
    }
}

#[derive(Debug)]
struct Rectangle {
    lebar: u32,
    tinggi: u32,
}

// `impl` mendefinisikan method/associated function untuk tipe.
impl Rectangle {
    // &self = borrow immutable ke instance (paling umum)
    fn luas(&self) -> u32 {
        self.lebar * self.tinggi
    }

    fn keliling(&self) -> u32 {
        2 * (self.lebar + self.tinggi)
    }

    fn is_persegi(&self) -> bool {
        self.lebar == self.tinggi
    }

    // Method bisa menerima parameter lain.
    fn bisa_menampung(&self, other: &Rectangle) -> bool {
        self.lebar >= other.lebar && self.tinggi >= other.tinggi
    }

    // Associated function (tidak punya self) -> constructor/convention: `new`, `persegi`, dll.
    fn persegi(sisi: u32) -> Self {
        Self {
            lebar: sisi,
            tinggi: sisi,
        }
    }
}
