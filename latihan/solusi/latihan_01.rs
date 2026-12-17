// Kunci jawaban Latihan 01
// Ini referensi. Coba kerjakan sendiri dulu di tests/latihan_01.rs

fn halo(nama: &str) -> String {
    format!("Halo, {nama}!")
}

fn celsius_ke_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn is_genap(n: i32) -> bool {
    n % 2 == 0
}

fn faktorial(n: u64) -> u64 {
    let mut hasil: u64 = 1;
    for i in 1..=n {
        hasil *= i;
    }
    hasil
}

fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

fn maks(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_halo() {
        assert_eq!(halo("Budi"), "Halo, Budi!");
        assert_eq!(halo("Rust"), "Halo, Rust!");
    }

    #[test]
    fn test_celsius_ke_fahrenheit() {
        assert_eq!(celsius_ke_fahrenheit(0.0), 32.0);
        assert_eq!(celsius_ke_fahrenheit(100.0), 212.0);
    }

    #[test]
    fn test_is_genap() {
        assert!(is_genap(2));
        assert!(is_genap(0));
        assert!(!is_genap(7));
    }

    #[test]
    fn test_faktorial() {
        assert_eq!(faktorial(0), 1);
        assert_eq!(faktorial(1), 1);
        assert_eq!(faktorial(5), 120);
    }

    #[test]
    fn test_fizzbuzz() {
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(7), "7");
    }

    #[test]
    fn test_maks() {
        assert_eq!(maks(3, 10), 10);
        assert_eq!(maks(99, 1), 99);
        assert_eq!(maks(-5, -2), -2);
    }
}
