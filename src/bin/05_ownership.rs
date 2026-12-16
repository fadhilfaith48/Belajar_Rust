// Materi 05: Ownership & Borrowing (inti Rust)
// Jalankan: cargo run --bin 05_ownership

fn main() {
    // =========================================================
    // 1. MASALAH YANG DISELESAIKAN OWNERSHIP
    // =========================================================
    // Di C/C++: manual alloc/free -> bisa double free / use-after-free / leak.
    // Di GC language (Java/Python/JS): garbage collector -> aman tapi ada overhead runtime.
    // Di Rust: ownership rules dicek saat COMPILE TIME -> aman tanpa GC.

    // =========================================================
    // 2. ATURAN OWNERSHIP
    // =========================================================
    // 1) Setiap nilai punya satu owner (variabel).
    // 2) Hanya ada satu owner pada satu waktu.
    // 3) Ketika owner keluar scope, nilai di-drop (memori dibebaskan).

    {
        let s = String::from("halo"); // s valid mulai dari sini
        println!("{s}");
    } // s keluar scope -> drop() dipanggil otomatis, memori heap dibebaskan
      // println!("{s}"); // ERROR: s tidak valid lagi

    // =========================================================
    // 3. MOVE (pemindahan kepemilikan)
    // =========================================================
    // Tipe yang menyimpan data di heap (seperti String) akan MOVE saat di-assign.
    let s1 = String::from("rust");
    let s2 = s1; // ownership pindah ke s2. s1 tidak valid lagi.
    // println!("{s1}"); // ERROR: value borrowed here after move
    println!("s2 = {s2}");

    // Kenapa move? Supaya tidak ada double-free saat s1 dan s2 keluar scope.

    // Move juga terjadi saat passing ke fungsi.
    let s3 = String::from("dipindah");
    ambil_ownership(s3);
    // println!("{s3}"); // ERROR: s3 sudah dipindah ke fungsi

    // Fungsi bisa mengembalikan ownership kembali.
    let s4 = String::from("kembali");
    let s4 = kembalikan_ownership(s4); // ambil kembali
    println!("s4 kembali: {s4}");

    // =========================================================
    // 4. COPY (tipe sederhana)
    // =========================================================
    // Tipe skalar sederhana (integer, bool, float, char, tuple dari tipe Copy)
    // di-COPY, bukan move, karena ukurannya tetap dan ada di stack.
    let x = 5;
    let y = x; // copy
    println!("x={x}, y={y}"); // keduanya masih valid

    // =========================================================
    // 5. CLONE (salin eksplisit data heap)
    // =========================================================
    let a = String::from("data penting");
    let b = a.clone(); // deep copy, mahal tapi eksplisit
    println!("a={a}, b={b}"); // keduanya valid

    // =========================================================
    // 6. REFERENCE & BORROWING
    // =========================================================
    // Daripada memindahkan ownership, kita bisa "meminjam" dengan reference (&).
    let kalimat = String::from("belajar rust itu seru");
    let panjang = hitung_panjang(&kalimat); // pinjam, tidak pindah
    println!("'{kalimat}' punya panjang {panjang}"); // kalimat masih valid

    // Reference secara default immutable (tidak bisa mengubah data yang dipinjam).

    // Mutable reference: boleh mengubah, tapi ada aturan ketat.
    let mut teks = String::from("halo");
    tambah_dunia(&mut teks);
    println!("Setelah diubah: {teks}");

    // =========================================================
    // 7. ATURAN BORROWING (dicek compiler)
    // =========================================================
    // Dalam satu scope/waktu:
    // - boleh BANYAK immutable reference (&T), ATAU
    // - boleh SATU mutable reference (&mut T)
    // - tidak boleh campur keduanya sekaligus.
    //
    // Ini mencegah data race saat compile time.

    let mut s = String::from("hello");

    let r1 = &s; // OK
    let r2 = &s; // OK, banyak immutable borrow boleh
    println!("r1={r1}, r2={r2}");
    // r1 dan r2 tidak dipakai lagi setelah ini (Non-Lexical Lifetimes / NLL)

    let r3 = &mut s; // OK sekarang, karena r1/r2 sudah tidak dipakai
    r3.push_str(" world");
    println!("r3={r3}");

    // Contoh yang akan ERROR kalau dibuka:
    // let r1 = &s;
    // let r2 = &mut s; // ERROR: cannot borrow as mutable because also borrowed as immutable
    // println!("{r1}, {r2}");

    // =========================================================
    // 8. DANGLING REFERENCE (dicegah compiler)
    // =========================================================
    // Rust tidak akan membiarkan reference menunjuk ke data yang sudah di-drop.
    // Fungsi di bawah ini akan ERROR kalau dibuka:
    // fn dangling() -> &String {
    //     let s = String::from("halo");
    //     &s // ERROR: s akan di-drop, reference jadi dangling
    // }
    // Solusinya: kembalikan String (ownership), bukan &String.

    // =========================================================
    // 9. SLICE (reference ke sebagian data)
    // =========================================================
    let kalimat2 = String::from("hello world");
    let hello = &kalimat2[0..5]; // slice
    let world = &kalimat2[6..11];
    println!("slice: '{hello}' dan '{world}'");

    // Bentuk singkat:
    let hello2 = &kalimat2[..5];
    let world2 = &kalimat2[6..];
    let semua = &kalimat2[..];
    println!("{hello2} | {world2} | {semua}");

    // String literal (&str) sebenarnya adalah slice.
    let literal: &str = "ini slice ke string di binary";

    // Contoh praktis: ambil kata pertama
    let kata = kata_pertama(&kalimat2);
    println!("Kata pertama: {kata}");
    println!("literal: {literal}");
}

fn ambil_ownership(s: String) {
    println!("fungsi menerima ownership: {s}");
} // s di-drop di sini

fn kembalikan_ownership(s: String) -> String {
    println!("fungsi akan mengembalikan: {s}");
    s // ownership dikembalikan ke pemanggil
}

fn hitung_panjang(s: &String) -> usize {
    s.len()
} // s adalah reference, jadi tidak ada yang di-drop

fn tambah_dunia(s: &mut String) {
    s.push_str(", dunia!");
}

// &str sebagai parameter lebih fleksibel daripada &String:
// bisa menerima &String maupun &str (string literal/slice).
fn kata_pertama(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    &s[..]
}
