// Materi 03: Fungsi, Statement vs Expression
// Jalankan: cargo run --bin 03_fungsi

fn main() {
    // Pemanggilan fungsi biasa.
    sapa("Ayu");

    // Fungsi dengan return value.
    let hasil = tambah(3, 5);
    println!("3 + 5 = {hasil}");

    // =========================================================
    // 1. STATEMENT vs EXPRESSION (penting di Rust)
    // =========================================================
    // - Statement: melakukan aksi, TIDAK menghasilkan nilai. Contoh: `let x = 5;`
    // - Expression: menghasilkan nilai. Contoh: `5 + 3`, pemanggilan fungsi,
    //   blok `{ ... }`, `if ... { ... } else { ... }`.
    //
    // Di Rust, `let y = (let x = 5);` itu ERROR karena `let` adalah statement.

    // Blok adalah expression: nilai terakhir (tanpa titik koma) menjadi nilai blok.
    let y = {
        let a = 10;
        let b = 20;
        a + b // <- TANPA titik koma: ini nilai yang dikembalikan blok
    };
    println!("Nilai dari blok: {y}"); // 30

    // Kalau kita tambah titik koma, expression-nya jadi "dibuang" dan blok
    // berakhir tanpa expression terakhir -> nilainya () (unit).
    let z = {
        let a = 10;
        let _ = a + 20; // ditambah `;` dan di-bind ke `_` -> statement, nilai dibuang
    };
    println!("Nilai z (unit): {:?}", z); // ()

    // =========================================================
    // 2. RETURN IMPLISIT
    // =========================================================
    // Fungsi mengembalikan nilai expression terakhir secara implisit.
    let luas = luas_persegi_panjang(4, 6);
    println!("Luas persegi panjang: {luas}");

    // `return` eksplisit tetap ada, berguna untuk keluar lebih awal.
    let kategori = kategori_nilai(85);
    println!("Kategori nilai 85: {kategori}");
    let kategori2 = kategori_nilai(120);
    println!("Kategori nilai 120: {kategori2}");

    // =========================================================
    // 3. FUNGSI TANPA RETURN VALUE
    // =========================================================
    // Jika fungsi tidak mengembalikan nilai, tipe kembalian adalah unit `()`.
    // Biasanya tidak perlu ditulis.
    cetak_garis();

    // =========================================================
    // 4. FUNGSI BISA MENERIMA FUNGSI? (sekilas)
    // =========================================================
    // Rust mendukung function pointer/closure (lebih lanjut nanti).
    let hasil2 = terapkan(5, dobel);
    println!("dobel(5) = {hasil2}");
}

// Parameter WAJIB punya anotasi tipe.
fn sapa(nama: &str) {
    println!("Halo, {nama}!");
}

// Tipe kembalian ditulis dengan `->`.
// Expression terakhir (tanpa `;`) adalah nilai return.
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

fn luas_persegi_panjang(panjang: u32, lebar: u32) -> u32 {
    // ini juga bisa: return panjang * lebar;
    panjang * lebar
}

fn kategori_nilai(nilai: i32) -> &'static str {
    // early return: langsung keluar dari fungsi
    if nilai < 0 || nilai > 100 {
        return "tidak valid";
    }

    if nilai >= 90 {
        "A"
    } else if nilai >= 75 {
        "B"
    } else if nilai >= 60 {
        "C"
    } else {
        "D"
    }
    // Tidak ada titik koma di atas: seluruh if-else ini adalah expression
    // yang jadi nilai return fungsi.
}

fn cetak_garis() {
    println!("{}", "-".repeat(30));
}

fn dobel(x: i32) -> i32 {
    x * 2
}

// Contoh menerima fungsi sebagai parameter.
fn terapkan(x: i32, f: fn(i32) -> i32) -> i32 {
    f(x)
}
