// Kunci jawaban Latihan 03

use std::collections::HashMap;

fn jumlah_genap(data: &[i32]) -> i32 {
    let mut total = 0;
    for &n in data {
        if n % 2 == 0 {
            total += n;
        }
    }
    total
    // alternatif: data.iter().filter(|n| *n % 2 == 0).sum()
}

fn nilai_terbesar(data: &[i32]) -> Option<i32> {
    if data.is_empty() {
        return None;
    }
    let mut max = data[0];
    for &n in &data[1..] {
        if n > max {
            max = n;
        }
    }
    Some(max)
}

fn frekuensi_kata(teks: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for kata in teks.split_whitespace() {
        let count = map.entry(kata.to_string()).or_insert(0);
        *count += 1;
    }
    map
}

fn parse_umur(s: &str) -> Result<u32, String> {
    let umur: u32 = s.parse().map_err(|_| "bukan angka".to_string())?;
    if umur > 150 {
        return Err("umur tidak realistis".to_string());
    }
    Ok(umur)
}

fn terbesar_generic<T: PartialOrd + Copy>(list: &[T]) -> Option<T> {
    if list.is_empty() {
        return None;
    }
    let mut max = list[0];
    for &item in &list[1..] {
        if item > max {
            max = item;
        }
    }
    Some(max)
}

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
