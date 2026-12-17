// Latihan 02 - Ownership, Struct, Enum (materi 05-07)
// Jalankan: cargo test --test latihan_02
//
// Isi bagian yang bertanda TODO.

fn panjang_kata_pertama(s: &str) -> usize {
    // TODO: kembalikan panjang kata pertama
    // Contoh: "hello world" -> 5
    // Jika hanya satu kata, kembalikan panjang seluruh string.
    todo!("isi fungsi panjang_kata_pertama")
}

#[derive(Debug, PartialEq)]
struct Rectangle {
    lebar: u32,
    tinggi: u32,
}

impl Rectangle {
    fn luas(&self) -> u32 {
        // TODO
        todo!("isi method luas")
    }

    fn keliling(&self) -> u32 {
        // TODO
        todo!("isi method keliling")
    }

    fn is_persegi(&self) -> bool {
        // TODO
        todo!("isi method is_persegi")
    }

    fn bisa_menampung(&self, other: &Rectangle) -> bool {
        // TODO: true jika self bisa menampung other (lebar & tinggi >=)
        todo!("isi method bisa_menampung")
    }
}

#[derive(Debug, PartialEq)]
enum Lampu {
    Merah,
    Kuning,
    Hijau,
}

impl Lampu {
    fn durasi_detik(&self) -> u32 {
        // TODO: Merah=60, Kuning=5, Hijau=45
        todo!("isi method durasi_detik")
    }
}

fn aman_bagi(a: i32, b: i32) -> Option<i32> {
    // TODO: None jika b == 0, selain itu Some(a / b)
    todo!("isi fungsi aman_bagi")
}

// ===================== TESTS (jangan diubah) =====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_panjang_kata_pertama() {
        assert_eq!(panjang_kata_pertama("hello world"), 5);
        assert_eq!(panjang_kata_pertama("rust"), 4);
        assert_eq!(panjang_kata_pertama("satu dua tiga"), 4);
    }

    #[test]
    fn test_rectangle() {
        let r = Rectangle { lebar: 30, tinggi: 50 };
        assert_eq!(r.luas(), 1500);
        assert_eq!(r.keliling(), 160);
        assert!(!r.is_persegi());

        let kotak = Rectangle { lebar: 10, tinggi: 10 };
        assert!(kotak.is_persegi());

        let kecil = Rectangle { lebar: 10, tinggi: 20 };
        assert!(r.bisa_menampung(&kecil));
        assert!(!kecil.bisa_menampung(&r));
    }

    #[test]
    fn test_lampu() {
        assert_eq!(Lampu::Merah.durasi_detik(), 60);
        assert_eq!(Lampu::Kuning.durasi_detik(), 5);
        assert_eq!(Lampu::Hijau.durasi_detik(), 45);
    }

    #[test]
    fn test_aman_bagi() {
        assert_eq!(aman_bagi(10, 2), Some(5));
        assert_eq!(aman_bagi(7, 3), Some(2));
        assert_eq!(aman_bagi(5, 0), None);
    }
}
