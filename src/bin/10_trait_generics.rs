// Materi 10: Trait & Generics (dasar)
// Jalankan: cargo run --bin 10_trait_generics

use std::fmt::Display;

// =========================================================
// 1. TRAIT: kontrak perilaku
// =========================================================
trait Ringkas {
    fn ringkas(&self) -> String;

    // Default method: implementor boleh pakai ini atau override.
    fn cetak_ringkas(&self) {
        println!("[Ringkas] {}", self.ringkas());
    }
}

struct Artikel {
    judul: String,
    penulis: String,
    #[allow(dead_code)] // sengaja ada untuk contoh field yang belum dipakai method
    isi: String,
}

struct Tweet {
    username: String,
    teks: String,
}

impl Ringkas for Artikel {
    fn ringkas(&self) -> String {
        format!("{} - oleh {}", self.judul, self.penulis)
    }
}

impl Ringkas for Tweet {
    fn ringkas(&self) -> String {
        format!("@{}: {}", self.username, self.teks)
    }
}

// =========================================================
// 2. GENERICS
// =========================================================
// Fungsi generic: bekerja untuk banyak tipe.
fn terbesar<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut max = list[0];
    for &item in &list[1..] {
        if item > max {
            max = item;
        }
    }
    max
}

// Struct generic.
#[derive(Debug)]
struct Pasangan<T> {
    a: T,
    b: T,
}

impl<T: Copy + PartialOrd> Pasangan<T> {
    fn terbesar(&self) -> T {
        if self.a >= self.b { self.a } else { self.b }
    }
}

// =========================================================
// 3. TRAIT SEBAGAI PARAMETER (trait bound)
// =========================================================
fn tampilkan_ringkas(item: &impl Ringkas) {
    println!("Ringkasan: {}", item.ringkas());
}

// Bentuk trait bound yang ekuivalen (lebih eksplisit saat parameter banyak):
fn tampilkan_ringkas2<T: Ringkas>(item: &T) {
    println!("Ringkasan2: {}", item.ringkas());
}

// Beberapa bound dengan `+`
fn tampilkan_ringkas_dan_display(item: &(impl Ringkas + Display)) {
    println!("display: {item}");
    println!("ringkas: {}", item.ringkas());
}

// where clause: lebih rapi untuk bound yang panjang
fn cetak_dua<T, U>(a: &T, b: &U)
where
    T: Ringkas + Display,
    U: Ringkas,
{
    println!("a = {a} | {}", a.ringkas());
    println!("b = {}", b.ringkas());
}

// =========================================================
// 4. RETURN TYPE impl Trait
// =========================================================
fn buat_tweet(username: &str, teks: &str) -> impl Ringkas {
    Tweet {
        username: username.to_string(),
        teks: teks.to_string(),
    }
}

fn main() {
    let artikel = Artikel {
        judul: String::from("Belajar Rust"),
        penulis: String::from("Andi"),
        isi: String::from("Rust itu aman dan cepat..."),
    };
    let tweet = Tweet {
        username: String::from("rustacean"),
        teks: String::from("ownership itu seru!"),
    };

    // Pakai method trait.
    println!("{}", artikel.ringkas());
    tweet.cetak_ringkas(); // default method

    // Trait sebagai parameter.
    tampilkan_ringkas(&artikel);
    tampilkan_ringkas2(&tweet);

    // Generic function.
    let angka = vec![10, 40, 20, 5];
    println!("Terbesar angka: {}", terbesar(&angka));
    let huruf = vec!['z', 'a', 'm'];
    println!("Terbesar huruf: {}", terbesar(&huruf));

    // Generic struct.
    let p = Pasangan { a: 10, b: 99 };
    println!("Pasangan: {:?}, terbesar: {}", p, p.terbesar());

    // impl Trait return
    let t = buat_tweet("budi", "lagi belajar trait");
    tampilkan_ringkas(&t);

    // Contoh kombinasi bound
    let item = ItemDisplay {
        nama: String::from("Pena"),
        harga: 5000,
    };
    tampilkan_ringkas_dan_display(&item);
    cetak_dua(&item, &artikel);
}

struct ItemDisplay {
    nama: String,
    harga: u32,
}

impl Ringkas for ItemDisplay {
    fn ringkas(&self) -> String {
        format!("{} (Rp{})", self.nama, self.harga)
    }
}

impl Display for ItemDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} - Rp{}", self.nama, self.harga)
    }
}
