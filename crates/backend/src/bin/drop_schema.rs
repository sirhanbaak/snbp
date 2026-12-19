//! Biner bantu pengujian: menghapus skema database uji (default `e2e_snbp_test`).
//!
//! Dipakai oleh `AGENTS.md` dan `scripts/clean-target.ps1` agar setiap run Playwright
//! dimulai dari skema yang bersih dan deterministik.
//!
//! Pemakaian:
//!   drop_schema            # menghapus skema `e2e_snbp_test`
//!   drop_schema --schema <nama>

use backend::config::validasi_nama_skema;
use sqlx::PgPool;

const SKEMA_DEFAULT: &str = "e2e_snbp_test";

/// Skema yang dilindungi: tidak boleh dihapus karena berisi data produksi/sistem.
fn skema_dilindungi(skema: &str) -> bool {
    let lower = skema.trim().to_ascii_lowercase();
    lower == "public" || lower == "information_schema" || lower.starts_with("pg_")
}

fn ambil_nama_skema() -> Result<String, String> {
    let args: Vec<String> = std::env::args().collect();

    if let Some(pos) = args.iter().position(|a| a == "--schema") {
        let Some(nilai) = args.get(pos + 1) else {
            return Err("Argumen --schema membutuhkan nama skema.".to_string());
        };
        return Ok(nilai.trim().to_string());
    }

    if let Some(arg) = args.iter().skip(1).find(|a| !a.starts_with('-')) {
        return Ok(arg.trim().to_string());
    }

    Ok(SKEMA_DEFAULT.to_string())
}

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

    let skema = match ambil_nama_skema() {
        Ok(s) => s,
        Err(pesan) => {
            eprintln!("Gagal: {pesan}");
            std::process::exit(2);
        }
    };

    if let Err(err) = validasi_nama_skema(&skema) {
        eprintln!("Gagal: {err}");
        std::process::exit(2);
    }

    if skema_dilindungi(&skema) {
        eprintln!(
            "Gagal: skema '{skema}' dilindungi dan tidak boleh dihapus (hanya skema uji khusus)."
        );
        std::process::exit(2);
    }

    let database_url = match std::env::var("DATABASE_URL") {
        Ok(val) if !val.trim().is_empty() => val,
        _ => {
            eprintln!("Gagal: variabel lingkungan DATABASE_URL wajib diisi di .env.");
            std::process::exit(2);
        }
    };

    let pool = match PgPool::connect(&database_url).await {
        Ok(p) => p,
        Err(err) => {
            eprintln!("Gagal terhubung ke database: {err}");
            std::process::exit(1);
        }
    };

    let sql = format!("DROP SCHEMA IF EXISTS \"{skema}\" CASCADE");
    let hasil = sqlx::query(&sql).execute(&pool).await;
    pool.close().await;

    match hasil {
        Ok(_) => println!("Skema uji \"{skema}\" berhasil dihapus (jika ada)."),
        Err(err) => {
            eprintln!("Gagal menghapus skema \"{skema}\": {err}");
            std::process::exit(1);
        }
    }
}
