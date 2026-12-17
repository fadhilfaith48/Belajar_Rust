// Latihan 03 - Collections, Error, Trait/Generics (materi 08-10)
// Jalankan: cargo test --test latihan_03

use std::collections::HashMap;

fn jumlah_genap(data: &[i32]) -> i32 {
    // TODO: jumlahkan semua angka genap
    todo!("isi fungsi jumlah_genap")
}

fn nilai_terbesar(data: &[i32]) -> Option<i32> {
    // TODO: None jika kosong, Some(terbesar) jika ada
    todo!("isi fungsi nilai_terbesar")
}

fn frekuensi_kata(teks: &str) -> HashMap<String, usize> {
    // TODO: hitung kemunculan tiap kata (dipisah whitespace)
    todo!("isi fungsi frekuensi_kata")
}

fn parse_umur(s: &str) -> Result<u32, String> {
    // TODO:
    // - bukan angka -> Err("bukan angka".to_string())
    // - > 150 -> Err("umur tidak realistis".to_string())
    // - selain itu Ok(umur)
    todo!("isi fungsi parse_umur")
}

fn terbesar_generic<T: PartialOrd + Copy>(list: &[T]) -> Option<T> {
    // TODO: None jika kosong, Some(nilai terbesar) jika ada
    todo!("isi fungsi terbesar_generic")
}

// ===================== TESTS (jangan diubah) =====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jumlah_genap() {
        assert_eq!(jumlah_genap(&[1, 2, 3, 4, 5, 6]), 12);
        assert_eq!(jumlah_genap(&[1, 3, 5]), 0);
        assert_eq!(jumlah_genap(&[]), 0);
    }

    #[test]
    fn test_nilai_terbesar() {
        assert_eq!(nilai_terbesar(&[3, 10, 2]), Some(10));
        assert_eq!(nilai_terbesar(&[-5, -1, -10]), Some(-1));
        assert_eq!(nilai_terbesar(&[]), None);
    }

    #[test]
    fn test_frekuensi_kata() {
        let hasil = frekuensi_kata("halo dunia halo");
        assert_eq!(hasil.get("halo"), Some(&2));
        assert_eq!(hasil.get("dunia"), Some(&1));
        assert_eq!(hasil.len(), 2);
    }

    #[test]
    fn test_parse_umur() {
        assert_eq!(parse_umur("20"), Ok(20));
        assert_eq!(parse_umur("abc"), Err("bukan angka".to_string()));
        assert_eq!(parse_umur("200"), Err("umur tidak realistis".to_string()));
    }

    #[test]
    fn test_terbesar_generic() {
        assert_eq!(terbesar_generic(&[1, 5, 3]), Some(5));
        assert_eq!(terbesar_generic(&['a', 'z', 'm']), Some('z'));
        let kosong: &[i32] = &[];
        assert_eq!(terbesar_generic(kosong), None);
    }
}
