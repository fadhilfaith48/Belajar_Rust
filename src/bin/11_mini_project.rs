// Materi 11: Mini Project - To-Do List CLI sederhana
// Jalankan: cargo run --bin 11_mini_project
//
// Project ini menggabungkan: struct, enum, Vec, String, match, impl,
// fungsi, ownership/borrowing, dan loop.

use std::io::{self, Write};

#[derive(Debug)]
struct Tugas {
    id: u32,
    judul: String,
    selesai: bool,
}

impl Tugas {
    fn baru(id: u32, judul: String) -> Self {
        Self {
            id,
            judul,
            selesai: false,
        }
    }

    fn tandai_selesai(&mut self) {
        self.selesai = true;
    }

    fn status_label(&self) -> &str {
        if self.selesai { "[x]" } else { "[ ]" }
    }
}

struct TodoList {
    daftar: Vec<Tugas>,
    next_id: u32,
}

impl TodoList {
    fn baru() -> Self {
        Self {
            daftar: Vec::new(),
            next_id: 1,
        }
    }

    fn tambah(&mut self, judul: String) {
        let tugas = Tugas::baru(self.next_id, judul);
        println!("Ditambahkan: {} {}", tugas.id, tugas.judul);
        self.daftar.push(tugas);
        self.next_id += 1;
    }

    fn tampilkan(&self) {
        if self.daftar.is_empty() {
            println!("(belum ada tugas)");
            return;
        }

        println!("\nDaftar Tugas:");
        for tugas in &self.daftar {
            println!("{} {} - {}", tugas.status_label(), tugas.id, tugas.judul);
        }
    }

    fn selesaikan(&mut self, id: u32) -> Result<(), String> {
        match self.daftar.iter_mut().find(|t| t.id == id) {
            Some(tugas) => {
                tugas.tandai_selesai();
                Ok(())
            }
            None => Err(format!("tugas dengan id {id} tidak ditemukan")),
        }
    }

    fn hapus(&mut self, id: u32) -> Result<Tugas, String> {
        if let Some(pos) = self.daftar.iter().position(|t| t.id == id) {
            Ok(self.daftar.remove(pos))
        } else {
            Err(format!("tugas dengan id {id} tidak ditemukan"))
        }
    }
}

enum Perintah {
    Tambah(String),
    List,
    Selesai(u32),
    Hapus(u32),
    Bantu,
    Keluar,
}

fn parse_perintah(input: &str) -> Result<Perintah, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("perintah kosong".to_string());
    }

    // splitn(2, ...) membagi jadi maksimal 2 bagian: perintah dan sisanya.
    let mut bagian = input.splitn(2, ' ');
    let cmd = bagian.next().unwrap_or("");
    let arg = bagian.next().unwrap_or("").trim();

    match cmd {
        "tambah" => {
            if arg.is_empty() {
                Err("pakai: tambah <judul tugas>".to_string())
            } else {
                Ok(Perintah::Tambah(arg.to_string()))
            }
        }
        "list" => Ok(Perintah::List),
        "selesai" => {
            let id = arg
                .parse::<u32>()
                .map_err(|_| "pakai: selesai <id>".to_string())?;
            Ok(Perintah::Selesai(id))
        }
        "hapus" => {
            let id = arg
                .parse::<u32>()
                .map_err(|_| "pakai: hapus <id>".to_string())?;
            Ok(Perintah::Hapus(id))
        }
        "bantu" => Ok(Perintah::Bantu),
        "keluar" => Ok(Perintah::Keluar),
        _ => Err(format!("perintah tidak dikenal: '{cmd}' (ketik 'bantu')")),
    }
}

fn tampilkan_bantuan() {
    println!("Perintah:");
    println!("  tambah <judul>  - tambah tugas baru");
    println!("  list            - lihat semua tugas");
    println!("  selesai <id>    - tandai tugas selesai");
    println!("  hapus <id>      - hapus tugas");
    println!("  bantu           - tampilkan bantuan");
    println!("  keluar          - keluar program");
}

fn baca_baris() -> io::Result<String> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input)
}

fn main() {
    println!("=== Mini To-Do List (Rust) ===");
    println!("Ketik 'bantu' untuk melihat perintah.\n");

    // Seed data supaya saat pertama jalan langsung ada contoh.
    let mut todo = TodoList::baru();
    todo.tambah("Belajar ownership Rust".to_string());
    todo.tambah("Coba bikin program kecil".to_string());
    todo.tampilkan();

    loop {
        print!("\n> ");
        // flush supaya prompt ">" langsung tampil sebelum input
        let _ = io::stdout().flush();

        let input = match baca_baris() {
            Ok(s) => s,
            Err(e) => {
                println!("Gagal membaca input: {e}");
                continue;
            }
        };

        let perintah = match parse_perintah(&input) {
            Ok(p) => p,
            Err(e) => {
                println!("Error: {e}");
                continue;
            }
        };

        match perintah {
            Perintah::Tambah(judul) => todo.tambah(judul),
            Perintah::List => todo.tampilkan(),
            Perintah::Selesai(id) => match todo.selesaikan(id) {
                Ok(()) => println!("Tugas {id} ditandai selesai."),
                Err(e) => println!("Error: {e}"),
            },
            Perintah::Hapus(id) => match todo.hapus(id) {
                Ok(t) => println!("Tugas dihapus: {}", t.judul),
                Err(e) => println!("Error: {e}"),
            },
            Perintah::Bantu => tampilkan_bantuan(),
            Perintah::Keluar => {
                println!("Sampai jumpa!");
                break;
            }
        }
    }
}
