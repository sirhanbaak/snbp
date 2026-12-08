use crate::audit::{catat_log_perubahan, hitung_perubahan, CatatLogParams};
use crate::auth::HanyaAdmin;
use crate::db::hash_kredensial;
use crate::error::AppError;
use crate::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde_json::json;
use shared::{
    validasi_email, validasi_nip, validasi_pin, AksiLog, HapusDataContohResponse, PenggunaDto,
    PenggunaInput, Peran,
};
use sqlx::Row;
use uuid::Uuid;

const PENGGUNA_LABEL_MAP: &[(&str, &str)] = &[
    ("nip", "NIP"),
    ("email", "Email Google"),
    ("nama", "Nama"),
    ("peran", "Peran"),
    ("aktif", "Status Aktif"),
    ("kata_sandi_diubah", "Kata Sandi"),
    ("pin_diubah", "PIN"),
];

fn row_to_pengguna_dto(row: &sqlx::postgres::PgRow) -> Result<PenggunaDto, AppError> {
    let peran_str: String = row.try_get("peran")?;
    let peran = Peran::dari_str(&peran_str)
        .ok_or_else(|| AppError::internal("Peran pengguna di basis data tidak valid."))?;

    let sandi_hash: Option<String> = row.try_get("kata_sandi_hash")?;
    let pin_hash: Option<String> = row.try_get("pin_hash")?;
    let google_sub: Option<String> = row.try_get("google_sub")?;

    Ok(PenggunaDto {
        id: row.try_get("id")?,
        nip: row.try_get("nip")?,
        email: row.try_get("email")?,
        nama: row.try_get("nama")?,
        peran,
        punya_kata_sandi: sandi_hash.is_some(),
        punya_pin: pin_hash.is_some(),
        terhubung_google: google_sub.is_some(),
        aktif: row.try_get("aktif")?,
        terakhir_login: row.try_get("terakhir_login")?,
        is_contoh: row.try_get("is_contoh")?,
        dibuat_pada: row.try_get("dibuat_pada")?,
        diubah_pada: row.try_get("diubah_pada")?,
    })
}

pub async fn list_pengguna(
    HanyaAdmin(_admin): HanyaAdmin,
    State(state): State<AppState>,
) -> Result<Json<Vec<PenggunaDto>>, AppError> {
    let rows = sqlx::query(
        "SELECT id, nip, email, nama, peran, kata_sandi_hash, pin_hash, google_sub,
                aktif, terakhir_login, is_contoh, dibuat_pada, diubah_pada
         FROM pengguna
         ORDER BY nama ASC, nip ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    rows.iter()
        .map(row_to_pengguna_dto)
        .collect::<Result<Vec<_>, _>>()
        .map(Json)
}

pub async fn create_pengguna(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Json(input): Json<PenggunaInput>,
) -> Result<(StatusCode, Json<PenggunaDto>), AppError> {
    let mut errors = Vec::new();
    let nip = match validasi_nip(&input.nip) {
        Ok(v) => v,
        Err(e) => {
            errors.push(e);
            String::new()
        }
    };
    let nama = input.nama.trim().to_string();
    if nama.is_empty() || nama.len() > 150 {
        errors.push("Nama pengguna wajib diisi (maksimal 150 karakter).".to_string());
    }
    let email = match input.email.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => match validasi_email(raw) {
            Ok(e) => Some(e),
            Err(msg) => {
                errors.push(msg);
                None
            }
        },
        None => None,
    };

    let sandi_raw = input
        .kata_sandi
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(pw) = sandi_raw {
        if pw.len() < 8 {
            errors.push("Kata sandi minimal 8 karakter.".to_string());
        }
    }

    let pin_raw = input
        .pin
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(validasi_pin)
        .transpose()
        .unwrap_or_else(|e| {
            errors.push(e);
            None
        });

    if sandi_raw.is_none() && pin_raw.is_none() && email.is_none() {
        errors.push(
            "Pengguna wajib memiliki minimal satu metode masuk (Kata Sandi, PIN, atau Email Google)."
                .to_string(),
        );
    }

    if !errors.is_empty() {
        return Err(AppError::validation("Data pengguna tidak valid.", errors));
    }

    let sandi_hash = sandi_raw
        .map(hash_kredensial)
        .transpose()
        .map_err(AppError::internal)?;
    let pin_hash = pin_raw
        .as_deref()
        .map(hash_kredensial)
        .transpose()
        .map_err(AppError::internal)?;

    let mut tx = state.pool.begin().await?;
    let row = sqlx::query(
        "INSERT INTO pengguna (nip, email, nama, peran, kata_sandi_hash, pin_hash, aktif, is_contoh)
         VALUES ($1, $2, $3, $4, $5, $6, $7, FALSE)
         RETURNING id, nip, email, nama, peran, kata_sandi_hash, pin_hash, google_sub,
                   aktif, terakhir_login, is_contoh, dibuat_pada, diubah_pada",
    )
    .bind(&nip)
    .bind(email.as_deref())
    .bind(&nama)
    .bind(input.peran.as_str())
    .bind(sandi_hash.as_deref())
    .bind(pin_hash.as_deref())
    .bind(input.aktif)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_pengguna_dto(&row)?;
    let sesudah_aman = json!({
        "nip": dto.nip,
        "email": dto.email,
        "nama": dto.nama,
        "peran": dto.peran.as_str(),
        "aktif": dto.aktif,
        "punya_kata_sandi": dto.punya_kata_sandi,
        "punya_pin": dto.punya_pin,
    });
    let perubahan = hitung_perubahan(&json!({}), &sesudah_aman, PENGGUNA_LABEL_MAP);

    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "pengguna",
            record_id: &dto.id.to_string(),
            aksi: AksiLog::Tambah,
            pelaku: &admin,
            data_sebelum: None,
            data_sesudah: Some(&sesudah_aman),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

pub async fn update_pengguna(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PenggunaInput>,
) -> Result<Json<PenggunaDto>, AppError> {
    let mut errors = Vec::new();
    let nip = match validasi_nip(&input.nip) {
        Ok(v) => v,
        Err(e) => {
            errors.push(e);
            String::new()
        }
    };
    let nama = input.nama.trim().to_string();
    if nama.is_empty() || nama.len() > 150 {
        errors.push("Nama pengguna wajib diisi (maksimal 150 karakter).".to_string());
    }
    let email = match input.email.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => match validasi_email(raw) {
            Ok(e) => Some(e),
            Err(msg) => {
                errors.push(msg);
                None
            }
        },
        None => None,
    };

    let sandi_baru = input
        .kata_sandi
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(pw) = sandi_baru {
        if pw.len() < 8 {
            errors.push("Kata sandi baru minimal 8 karakter.".to_string());
        }
    }

    let pin_baru = input
        .pin
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(validasi_pin)
        .transpose()
        .unwrap_or_else(|e| {
            errors.push(e);
            None
        });

    if !errors.is_empty() {
        return Err(AppError::validation("Data pengguna tidak valid.", errors));
    }

    let mut tx = state.pool.begin().await?;
    let before_row = sqlx::query(
        "SELECT id, nip, email, nama, peran, kata_sandi_hash, pin_hash, google_sub,
                aktif, terakhir_login, is_contoh, dibuat_pada, diubah_pada
         FROM pengguna WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(before_row) = before_row else {
        return Err(AppError::not_found("Pengguna tidak ditemukan."));
    };
    let sebelum_dto = row_to_pengguna_dto(&before_row)?;
    let existing_sandi_hash: Option<String> = before_row.try_get("kata_sandi_hash")?;
    let existing_pin_hash: Option<String> = before_row.try_get("pin_hash")?;

    let final_sandi_hash = match sandi_baru {
        Some(pw) => Some(hash_kredensial(pw).map_err(AppError::internal)?),
        None => existing_sandi_hash,
    };
    let final_pin_hash = match pin_baru {
        Some(ref p) => Some(hash_kredensial(p).map_err(AppError::internal)?),
        None => existing_pin_hash,
    };

    if final_sandi_hash.is_none() && final_pin_hash.is_none() && email.is_none() {
        return Err(AppError::validation(
            "Data pengguna tidak valid.",
            vec!["Pengguna wajib memiliki minimal satu metode masuk (Kata Sandi, PIN, atau Email Google).".to_string()],
        ));
    }

    let email_berubah = sebelum_dto.email.as_deref().map(str::to_ascii_lowercase)
        != email.as_deref().map(str::to_ascii_lowercase);

    let row = sqlx::query(
        "UPDATE pengguna
         SET nip = $1,
             email = $2,
             nama = $3,
             peran = $4,
             kata_sandi_hash = $5,
             pin_hash = $6,
             google_sub = CASE WHEN $9 = TRUE THEN NULL ELSE google_sub END,
             aktif = $7,
             gagal_login_berturut = CASE WHEN $7 = TRUE THEN 0 ELSE gagal_login_berturut END,
             dikunci_sampai = CASE WHEN $7 = TRUE THEN NULL ELSE dikunci_sampai END,
             diubah_pada = now()
         WHERE id = $8
         RETURNING id, nip, email, nama, peran, kata_sandi_hash, pin_hash, google_sub,
                   aktif, terakhir_login, is_contoh, dibuat_pada, diubah_pada",
    )
    .bind(&nip)
    .bind(email.as_deref())
    .bind(&nama)
    .bind(input.peran.as_str())
    .bind(final_sandi_hash.as_deref())
    .bind(final_pin_hash.as_deref())
    .bind(input.aktif)
    .bind(id)
    .bind(email_berubah)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_pengguna_dto(&row)?;
    let sebelum_aman = json!({
        "nip": sebelum_dto.nip,
        "email": sebelum_dto.email,
        "nama": sebelum_dto.nama,
        "peran": sebelum_dto.peran.as_str(),
        "aktif": sebelum_dto.aktif,
        "kata_sandi_diubah": false,
        "pin_diubah": false,
    });
    let sesudah_aman = json!({
        "nip": dto.nip,
        "email": dto.email,
        "nama": dto.nama,
        "peran": dto.peran.as_str(),
        "aktif": dto.aktif,
        "kata_sandi_diubah": sandi_baru.is_some(),
        "pin_diubah": pin_baru.is_some(),
    });
    let perubahan = hitung_perubahan(&sebelum_aman, &sesudah_aman, PENGGUNA_LABEL_MAP);

    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "pengguna",
            record_id: &id.to_string(),
            aksi: AksiLog::Ubah,
            pelaku: &admin,
            data_sebelum: Some(&sebelum_aman),
            data_sesudah: Some(&sesudah_aman),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    Ok(Json(dto))
}

pub async fn hapus_data_contoh(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
) -> Result<Json<HapusDataContohResponse>, AppError> {
    let mut tx = state.pool.begin().await?;

    let ada_admin_resmi: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM pengguna
            WHERE peran = 'administrator' AND aktif = TRUE AND is_contoh = FALSE
        )",
    )
    .fetch_one(&mut *tx)
    .await?;

    if !ada_admin_resmi {
        return Err(AppError::conflict(
            "Tidak dapat menghapus data contoh karena belum ada akun Administrator resmi (non-contoh) yang aktif. Buat akun Administrator resmi terlebih dahulu agar akses sistem tidak terkunci.",
        ));
    }

    let pemetaan_dihapus = sqlx::query("DELETE FROM pemetaan_mapel WHERE is_contoh = TRUE")
        .execute(&mut *tx)
        .await?
        .rows_affected();

    let prodi_dihapus = sqlx::query(
        "DELETE FROM program_studi ps
         WHERE ps.is_contoh = TRUE
           AND NOT EXISTS (SELECT 1 FROM pemetaan_mapel pm WHERE pm.program_studi_id = ps.id)",
    )
    .execute(&mut *tx)
    .await?
    .rows_affected();

    let mapel_dihapus = sqlx::query(
        "DELETE FROM mata_pelajaran mp
         WHERE mp.is_contoh = TRUE
           AND NOT EXISTS (
               SELECT 1 FROM pemetaan_mapel pm
               WHERE pm.kode_mapel_1 = mp.kode_mapel OR pm.kode_mapel_2 = mp.kode_mapel
           )",
    )
    .execute(&mut *tx)
    .await?
    .rows_affected();

    let pengguna_dihapus = sqlx::query(
        "DELETE FROM pengguna p
         WHERE p.is_contoh = TRUE
           AND p.id <> $1
           AND NOT EXISTS (
               SELECT 1 FROM pemetaan_mapel pm
               WHERE pm.dibuat_oleh = p.id OR pm.diubah_oleh = p.id
           )",
    )
    .bind(admin.id)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    let ringkasan = json!({
        "pemetaan_dihapus": pemetaan_dihapus,
        "prodi_dihapus": prodi_dihapus,
        "mapel_dihapus": mapel_dihapus,
        "pengguna_dihapus": pengguna_dihapus,
    });
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "pengguna",
            record_id: "hapus_data_contoh",
            aksi: AksiLog::Hapus,
            pelaku: &admin,
            data_sebelum: None,
            data_sesudah: Some(&ringkasan),
            daftar_perubahan: &[],
        },
    )
    .await?;

    tx.commit().await?;

    Ok(Json(HapusDataContohResponse {
        pesan: "Data contoh pratinjau berhasil dibersihkan tanpa memengaruhi data resmi."
            .to_string(),
        pemetaan_dihapus,
        prodi_dihapus,
        mapel_dihapus,
        pengguna_dihapus,
    }))
}
