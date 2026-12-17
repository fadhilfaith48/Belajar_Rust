// Latihan 01 - Dasar (materi 01-04)
// Jalankan: cargo test --test latihan_01
//
// Isi fungsi-fungsi di bawah ini. Jangan ubah nama fungsi/signature,
// karena dipakai oleh test.

fn halo(nama: &str) -> String {
    // TODO: kembalikan "Halo, <nama>!"
    todo!("isi fungsi halo")
}

fn celsius_ke_fahrenheit(c: f64) -> f64 {
    // TODO: rumus F = C * 9/5 + 32
    todo!("isi fungsi celsius_ke_fahrenheit")
}

fn is_genap(n: i32) -> bool {
    // TODO: true jika genap
    todo!("isi fungsi is_genap")
}

fn faktorial(n: u64) -> u64 {
    // TODO: 0! = 1, n! = 1*2*...*n
    todo!("isi fungsi faktorial")
}

fn fizzbuzz(n: u32) -> String {
    // TODO:
    // kelipatan 3 dan 5 -> "FizzBuzz"
    // kelipatan 3 -> "Fizz"
    // kelipatan 5 -> "Buzz"
    // selain itu -> angka sebagai string
    todo!("isi fungsi fizzbuzz")
}

fn maks(a: i32, b: i32) -> i32 {
    // TODO: kembalikan nilai terbesar (tanpa `return` eksplisit)
    todo!("isi fungsi maks")
}

// ===================== TESTS (jangan diubah) =====================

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
