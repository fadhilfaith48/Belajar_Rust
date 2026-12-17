// Kunci jawaban Latihan 02

fn panjang_kata_pertama(s: &str) -> usize {
    match s.find(' ') {
        Some(i) => i,
        None => s.len(),
    }
    // alternatif: s.split_whitespace().next().map(|k| k.len()).unwrap_or(0)
}

#[derive(Debug, PartialEq)]
struct Rectangle {
    lebar: u32,
    tinggi: u32,
}

impl Rectangle {
    fn luas(&self) -> u32 {
        self.lebar * self.tinggi
    }

    fn keliling(&self) -> u32 {
        2 * (self.lebar + self.tinggi)
    }

    fn is_persegi(&self) -> bool {
        self.lebar == self.tinggi
    }

    fn bisa_menampung(&self, other: &Rectangle) -> bool {
        self.lebar >= other.lebar && self.tinggi >= other.tinggi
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
        match self {
            Lampu::Merah => 60,
            Lampu::Kuning => 5,
            Lampu::Hijau => 45,
        }
    }
}

fn aman_bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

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
