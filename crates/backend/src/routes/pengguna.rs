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
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

const PENGGUNA_LABEL_MAP: &[(&str, &str)] = &[
    ("nip", "NIP"),
    ("email", "Email Google"),
    ("nama", "Nama"),
    ("peran", "Peran"),
    ("fakultas_id", "Fakultas"),
    ("aktif", "Status Aktif"),
    ("kata_sandi_diubah", "Kata Sandi"),
    ("pin_diubah", "PIN"),
];

const SELECT_PENGGUNA_BASE: &str = "
    SELECT p.id, p.nip, p.email, p.nama, p.peran, p.fakultas_id,
           f.nama_fakultas, f.kode_fakultas,
           p.kata_sandi_hash, p.pin_hash, p.google_sub,
           p.aktif, p.terakhir_login, p.is_contoh, p.dibuat_pada, p.diubah_pada
    FROM pengguna p
    LEFT JOIN fakultas f ON f.fakultas_id = p.fakultas_id
";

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
        fakultas_id: if peran == Peran::Administrator {
            None
        } else {
            row.try_get("fakultas_id")?
        },
        nama_fakultas: if peran == Peran::Administrator {
            None
        } else {
            row.try_get("nama_fakultas")?
        },
        kode_fakultas: if peran == Peran::Administrator {
            None
        } else {
            row.try_get("kode_fakultas")?
        },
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

async fn validasi_fakultas_pengguna_tx(
    tx: &mut Transaction<'_, Postgres>,
    peran: Peran,
    fakultas_id: Option<i32>,
) -> Result<Option<i32>, AppError> {
    if peran == Peran::Administrator {
        return Ok(None);
    }
    let Some(fid) = fakultas_id else {
        return Err(AppError::validation(
            "Data pengguna tidak valid.",
            vec!["Fakultas wajib dipilih untuk peran di tingkat fakultas.".to_string()],
        ));
    };
    if fid <= 0 {
        return Err(AppError::validation(
            "Data pengguna tidak valid.",
            vec!["ID fakultas tidak valid.".to_string()],
        ));
    }
    let ada: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM fakultas WHERE fakultas_id = $1)",
    )
    .bind(fid)
    .fetch_one(&mut **tx)
    .await?;
    if !ada {
        return Err(AppError::validation(
            "Referensi fakultas tidak ditemukan.",
            vec![format!("Fakultas dengan ID {fid} tidak terdaftar pada tabel referensi.")],
        ));
    }
    Ok(Some(fid))
}

async fn fetch_pengguna_by_id_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<PenggunaDto>, AppError> {
    let sql = format!("{SELECT_PENGGUNA_BASE} WHERE p.id = $1");
    let row = sqlx::query(&sql).bind(id).fetch_optional(&mut **tx).await?;
    row.as_ref().map(row_to_pengguna_dto).transpose()
}

pub async fn list_pengguna(
    HanyaAdmin(_admin): HanyaAdmin,
    State(state): State<AppState>,
) -> Result<Json<Vec<PenggunaDto>>, AppError> {
    let sql = format!("{SELECT_PENGGUNA_BASE} ORDER BY p.nama ASC, p.nip ASC");
    let rows = sqlx::query(&sql).fetch_all(&state.pool).await?;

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
    let final_fakultas_id =
        validasi_fakultas_pengguna_tx(&mut tx, input.peran, input.fakultas_id).await?;

    let new_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pengguna (nip, email, nama, peran, fakultas_id, kata_sandi_hash, pin_hash, aktif, is_contoh)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, FALSE)
         RETURNING id",
    )
    .bind(&nip)
    .bind(email.as_deref())
    .bind(&nama)
    .bind(input.peran.as_str())
    .bind(final_fakultas_id)
    .bind(sandi_hash.as_deref())
    .bind(pin_hash.as_deref())
    .bind(input.aktif)
    .fetch_one(&mut *tx)
    .await?;

    let dto = fetch_pengguna_by_id_tx(&mut tx, new_id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat pengguna yang baru dibuat."))?;
    let sesudah_aman = json!({
        "nip": dto.nip,
        "email": dto.email,
        "nama": dto.nama,
        "peran": dto.peran.as_str(),
        "fakultas_id": dto.fakultas_id,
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
    state.cache.invalidate_fakultas();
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
    let before_sql = format!("{SELECT_PENGGUNA_BASE} WHERE p.id = $1");
    let before_row = sqlx::query(&before_sql)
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

    let final_fakultas_id =
        validasi_fakultas_pengguna_tx(&mut tx, input.peran, input.fakultas_id).await?;

    sqlx::query(
        "UPDATE pengguna
         SET nip = $1,
             email = $2,
             nama = $3,
             peran = $4,
             fakultas_id = $5,
             kata_sandi_hash = $6,
             pin_hash = $7,
             google_sub = CASE WHEN $10 = TRUE THEN NULL ELSE google_sub END,
             aktif = $8,
             gagal_login_berturut = CASE WHEN $8 = TRUE THEN 0 ELSE gagal_login_berturut END,
             dikunci_sampai = CASE WHEN $8 = TRUE THEN NULL ELSE dikunci_sampai END,
             diubah_pada = now()
         WHERE id = $9",
    )
    .bind(&nip)
    .bind(email.as_deref())
    .bind(&nama)
    .bind(input.peran.as_str())
    .bind(final_fakultas_id)
    .bind(final_sandi_hash.as_deref())
    .bind(final_pin_hash.as_deref())
    .bind(input.aktif)
    .bind(id)
    .bind(email_berubah)
    .execute(&mut *tx)
    .await?;

    let dto = fetch_pengguna_by_id_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat pengguna setelah pembaruan."))?;
    let sebelum_aman = json!({
        "nip": sebelum_dto.nip,
        "email": sebelum_dto.email,
        "nama": sebelum_dto.nama,
        "peran": sebelum_dto.peran.as_str(),
        "fakultas_id": sebelum_dto.fakultas_id,
        "aktif": sebelum_dto.aktif,
        "kata_sandi_diubah": false,
        "pin_diubah": false,
    });
    let sesudah_aman = json!({
        "nip": dto.nip,
        "email": dto.email,
        "nama": dto.nama,
        "peran": dto.peran.as_str(),
        "fakultas_id": dto.fakultas_id,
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
    state.cache.invalidate_fakultas();
    state.cache.clear_sessions();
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
    state.cache.clear_all();

    Ok(Json(HapusDataContohResponse {
        pesan: "Data contoh pratinjau berhasil dibersihkan tanpa memengaruhi data resmi."
            .to_string(),
        pemetaan_dihapus,
        prodi_dihapus,
        mapel_dihapus,
        pengguna_dihapus,
    }))
}
