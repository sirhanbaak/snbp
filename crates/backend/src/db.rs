use crate::config::validasi_nama_skema;
use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHasher};
use rand::rngs::OsRng;
use rust_decimal::Decimal;
use sqlx::postgres::PgPoolOptions;
use sqlx::{Executor, PgPool};
use std::str::FromStr;
use std::time::Duration;
use uuid::Uuid;

const MIGRATION_SQL: &str = include_str!("../../../migrations/001_init_snpmb.sql");

pub async fn buat_pool(database_url: &str, schema: &str) -> Result<PgPool, anyhow::Error> {
    validasi_nama_skema(schema)?;
    let schema_owned = schema.to_string();
    let mut opts = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(0)
        .test_before_acquire(true)
        .idle_timeout(Duration::from_secs(45))
        .max_lifetime(Duration::from_secs(240))
        .acquire_timeout(Duration::from_secs(30));

    if schema_owned != "public" {
        let s = schema_owned;
        opts = opts.after_connect(move |conn, _meta| {
            let s = s.clone();
            Box::pin(async move {
                let stmt = format!(
                    "CREATE SCHEMA IF NOT EXISTS \"{s}\"; SET search_path TO \"{s}\", public;"
                );
                conn.execute(stmt.as_str()).await?;
                Ok(())
            })
        });
    }

    let pool = opts.connect(database_url).await?;

    Ok(pool)
}

/// Menandakan error koneksi/IO SQLx yang bersifat sementara (mis. koneksi idle ditutup oleh host remote).
pub fn is_transient_db_error(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Io(_) | sqlx::Error::Protocol(_) | sqlx::Error::WorkerCrashed
    )
}

/// Menjalankan operasi baca SQLx dengan 1 kali percobaan ulang saat terjadi pemutusan koneksi sementara.
pub async fn retry_read_once<T, F, Fut>(label: &str, mut op: F) -> Result<T, sqlx::Error>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, sqlx::Error>>,
{
    match op().await {
        Ok(val) => Ok(val),
        Err(err) if is_transient_db_error(&err) => {
            tracing::warn!(
                operasi = label,
                error = %err,
                "Koneksi DB terputus sementara, mencoba ulang sekali"
            );
            op().await
        }
        Err(err) => Err(err),
    }
}

pub async fn jalankan_migrasi(pool: &PgPool, schema: &str) -> Result<(), anyhow::Error> {
    validasi_nama_skema(schema)?;
    if schema != "public" {
        let create_schema = format!("CREATE SCHEMA IF NOT EXISTS \"{schema}\"");
        sqlx::query(&create_schema).execute(pool).await?;
    }
    sqlx::raw_sql(MIGRATION_SQL).execute(pool).await?;
    Ok(())
}

pub fn hash_kredensial(raw: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(raw.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("Gagal melakukan hash kredensial: {e}"))?;
    Ok(hash.to_string())
}

pub async fn seed_data_contoh(pool: &PgPool) -> Result<(), anyhow::Error> {
    let admin_pw = hash_kredensial("AdminContoh#2026")?;
    let admin_pin = hash_kredensial("123456")?;
    let pengelola_pw = hash_kredensial("Pengelola#2026")?;
    let pengelola_pin = hash_kredensial("654321")?;

    let mut tx = pool.begin().await?;

    let admin_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pengguna (nip, email, nama, peran, kata_sandi_hash, pin_hash, aktif, is_contoh)
         VALUES ($1, $2, $3, 'administrator', $4, $5, TRUE, TRUE)
         ON CONFLICT (nip) DO UPDATE SET
            email = EXCLUDED.email,
            nama = EXCLUDED.nama,
            peran = EXCLUDED.peran,
            kata_sandi_hash = EXCLUDED.kata_sandi_hash,
            pin_hash = EXCLUDED.pin_hash,
            aktif = TRUE,
            is_contoh = TRUE,
            gagal_login_berturut = 0,
            dikunci_sampai = NULL
         RETURNING id",
    )
    .bind("198001012005011001")
    .bind("admin.contoh@gmail.com")
    .bind("Dr. Hendra Wijaya (Contoh Admin)")
    .bind(&admin_pw)
    .bind(&admin_pin)
    .fetch_one(&mut *tx)
    .await?;

    let pengelola_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pengguna (nip, email, nama, peran, fakultas_id, kata_sandi_hash, pin_hash, aktif, is_contoh)
         VALUES ($1, $2, $3, 'staff', 4, $4, $5, TRUE, TRUE)
         ON CONFLICT (nip) DO UPDATE SET
            email = EXCLUDED.email,
            nama = EXCLUDED.nama,
            peran = EXCLUDED.peran,
            fakultas_id = EXCLUDED.fakultas_id,
            kata_sandi_hash = EXCLUDED.kata_sandi_hash,
            pin_hash = EXCLUDED.pin_hash,
            aktif = TRUE,
            is_contoh = TRUE,
            gagal_login_berturut = 0,
            dikunci_sampai = NULL
         RETURNING id",
    )
    .bind("199005152018032002")
    .bind("pengelola.contoh@gmail.com")
    .bind("Rina Kusuma, M.Kom. (Contoh Pengelola)")
    .bind(&pengelola_pw)
    .bind(&pengelola_pin)
    .fetch_one(&mut *tx)
    .await?;

    let mapel_contoh = [
        ("MAT-L", "Matematika Tingkat Lanjut", "IPA", "mapel_tka_pilihan"),
        ("FIS", "Fisika", "IPA", "mapel_tka_pilihan"),
        ("KIM", "Kimia", "IPA", "mapel_tka_pilihan"),
        ("BIO", "Biologi", "IPA", "mapel_tka_pilihan"),
        ("EKO", "Ekonomi", "IPS", "bukan_mapel_tka"),
        ("BING", "Bahasa Inggris", "BAHASA", "mapel_tka_wajib"),
    ];
    for (kode, nama, kelompok, status_tka) in mapel_contoh {
        sqlx::query(
            "INSERT INTO mata_pelajaran (kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh)
             VALUES ($1, $2, $3, $4, TRUE, TRUE)
             ON CONFLICT (kode_mapel) DO NOTHING",
        )
        .bind(kode)
        .bind(nama)
        .bind(kelompok)
        .bind(status_tka)
        .execute(&mut *tx)
        .await?;
    }

    let prodi_contoh = [
        ("TI-S1", "Teknik Informatika", "S1", "TEKNIK", 4i32),
        ("SI-S1", "Sistem Informasi", "S1", "MATEMATIKA DAN ILMU PENGETAHUAN ALAM", 8i32),
        ("MAN-S1", "Manajemen", "S1", "EKONOMI DAN BISNIS", 2i32),
        ("KED-S1", "Kedokteran", "S1", "KEDOKTERAN", 9i32),
    ];
    for (kode, nama, jenjang, fakultas, fakultas_id) in prodi_contoh {
        sqlx::query(
            "INSERT INTO program_studi (kode_prodi, nama_prodi, jenjang, fakultas, fakultas_id, aktif, is_contoh)
             VALUES ($1, $2, $3, $4, $5, TRUE, TRUE)
             ON CONFLICT (kode_prodi) DO NOTHING",
        )
        .bind(kode)
        .bind(nama)
        .bind(jenjang)
        .bind(fakultas)
        .bind(fakultas_id)
        .execute(&mut *tx)
        .await?;
    }

    let ti_id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM program_studi WHERE kode_prodi = 'TI-S1'")
            .fetch_optional(&mut *tx)
            .await?;
    if let Some(pid) = ti_id {
        sqlx::query(
            "INSERT INTO pemetaan_mapel
                (program_studi_id, kode_prodi, jenis_sekolah, kurikulum_sma, jurusan_sma, jurusan_smk, kode_mapel_1, kode_mapel_2, bobot_mapel_1, bobot_mapel_2, bobot_prestasi, status, catatan, is_contoh, dibuat_oleh, diubah_oleh)
             VALUES ($1, 'TI-S1', 'SMA', 'kurtilas', 'IPA', NULL, 'MAT-L', 'FIS', $2, $3, $4, 'aktif', 'Pemetaan contoh pratinjau SNBP', TRUE, $5, $5)
             ON CONFLICT (kode_prodi, jenis_sekolah, COALESCE(kurikulum_sma, ''), COALESCE(jurusan_sma, ''), COALESCE(jurusan_smk_id, 0)) DO NOTHING",
        )
        .bind(pid)
        .bind(Decimal::from_str("22.50")?)
        .bind(Decimal::from_str("17.50")?)
        .bind(Decimal::from_str("10.00")?)
        .bind(pengelola_id)
        .execute(&mut *tx)
        .await?;
    }

    let man_id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM program_studi WHERE kode_prodi = 'MAN-S1'")
            .fetch_optional(&mut *tx)
            .await?;
    if let Some(pid) = man_id {
        sqlx::query(
            "INSERT INTO pemetaan_mapel
                (program_studi_id, kode_prodi, jenis_sekolah, kurikulum_sma, jurusan_sma, jurusan_smk, kode_mapel_1, kode_mapel_2, bobot_mapel_1, bobot_mapel_2, bobot_prestasi, status, catatan, is_contoh, dibuat_oleh, diubah_oleh)
             VALUES ($1, 'MAN-S1', 'SMA', 'kurtilas', 'IPS', NULL, 'EKO', NULL, $2, $3, $4, 'aktif', 'Contoh pemetaan 1 mata pelajaran', TRUE, $5, $5)
             ON CONFLICT (kode_prodi, jenis_sekolah, COALESCE(kurikulum_sma, ''), COALESCE(jurusan_sma, ''), COALESCE(jurusan_smk_id, 0)) DO NOTHING",
        )
        .bind(pid)
        .bind(Decimal::from_str("40.00")?)
        .bind(Decimal::from_str("0.00")?)
        .bind(Decimal::from_str("10.00")?)
        .bind(admin_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}
