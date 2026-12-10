use crate::audit::{catat_log_perubahan, hitung_perubahan, CatatLogParams};
use crate::auth::{HanyaAdmin, PenggunaTerautentikasi};
use crate::error::AppError;
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use shared::{
    parse_csv_mata_pelajaran, parse_csv_program_studi, templat_csv_mata_pelajaran,
    templat_csv_program_studi, AksiLog, FakultasDto, FakultasInput, ImporReferensiRequest,
    ImporReferensiResponse, JurusanSmkDto, JurusanSmkInput, MataPelajaranDto, MataPelajaranInput,
    Peran, ProgramStudiDto, ProgramStudiInput, StatusTkaMapel,
};
use sqlx::{Postgres, QueryBuilder, Row, Transaction};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct ReferensiQuery {
    pub aktif_only: Option<bool>,
}

const FAKULTAS_LABEL_MAP: &[(&str, &str)] = &[
    ("fakultas_id", "ID Fakultas"),
    ("nama_fakultas", "Nama Fakultas"),
    ("kode_fakultas", "Kode Fakultas"),
    ("aktif", "Status Aktif"),
];

const JURUSAN_SMK_LABEL_MAP: &[(&str, &str)] = &[
    ("jurusan_smk_id", "ID Jurusan SMK"),
    ("nama_jurusan", "Nama Jurusan SMK"),
    ("aktif", "Status Aktif"),
];

const PRODI_LABEL_MAP: &[(&str, &str)] = &[
    ("kode_prodi", "Kode Program Studi"),
    ("nama_prodi", "Nama Program Studi"),
    ("jenjang", "Jenjang"),
    ("fakultas_id", "ID Fakultas"),
    ("fakultas", "Fakultas"),
    ("aktif", "Status Aktif"),
];

const SELECT_PRODI_BASE: &str = "
    SELECT ps.id, ps.kode_prodi, ps.nama_prodi, ps.jenjang,
           COALESCE(f.nama_fakultas, ps.fakultas) AS fakultas,
           ps.fakultas_id, f.kode_fakultas, ps.aktif, ps.is_contoh,
           ps.dibuat_pada, ps.diubah_pada
    FROM program_studi ps
    LEFT JOIN fakultas f ON f.fakultas_id = ps.fakultas_id
";

fn row_to_fakultas_dto(row: &sqlx::postgres::PgRow) -> Result<FakultasDto, AppError> {
    Ok(FakultasDto {
        fakultas_id: row.try_get("fakultas_id")?,
        nama_fakultas: row.try_get("nama_fakultas")?,
        kode_fakultas: row.try_get("kode_fakultas")?,
        aktif: row.try_get("aktif")?,
        nama_dekan: row.try_get("nama_dekan").ok().flatten(),
        nip_dekan: row.try_get("nip_dekan").ok().flatten(),
        dibuat_pada: row.try_get("dibuat_pada")?,
        diubah_pada: row.try_get("diubah_pada")?,
    })
}

fn row_to_jurusan_smk_dto(row: &sqlx::postgres::PgRow) -> Result<JurusanSmkDto, AppError> {
    Ok(JurusanSmkDto {
        jurusan_smk_id: row.try_get("jurusan_smk_id")?,
        nama_jurusan: row.try_get("nama_jurusan")?,
        aktif: row.try_get("aktif")?,
        dibuat_pada: row.try_get("dibuat_pada")?,
        diubah_pada: row.try_get("diubah_pada")?,
    })
}

fn validasi_jurusan_smk_input(input: &JurusanSmkInput) -> Result<JurusanSmkInput, Vec<String>> {
    let mut err = Vec::new();
    let nama = input.nama_jurusan.trim().to_string();
    if input.jurusan_smk_id <= 0 {
        err.push("ID jurusan SMK (jurusan_smk_id) wajib bilangan bulat positif.".to_string());
    }
    if nama.is_empty() || nama.len() > 150 {
        err.push("Nama jurusan SMK wajib diisi (maksimal 150 karakter).".to_string());
    }
    if err.is_empty() {
        Ok(JurusanSmkInput {
            jurusan_smk_id: input.jurusan_smk_id,
            nama_jurusan: nama,
            aktif: input.aktif,
        })
    } else {
        Err(err)
    }
}

fn row_to_prodi_dto(row: &sqlx::postgres::PgRow) -> Result<ProgramStudiDto, AppError> {
    Ok(ProgramStudiDto {
        id: row.try_get("id")?,
        kode_prodi: row.try_get("kode_prodi")?,
        nama_prodi: row.try_get("nama_prodi")?,
        jenjang: row.try_get("jenjang")?,
        fakultas: row.try_get("fakultas")?,
        fakultas_id: row.try_get("fakultas_id")?,
        kode_fakultas: row.try_get("kode_fakultas")?,
        aktif: row.try_get("aktif")?,
        is_contoh: row.try_get("is_contoh")?,
        dibuat_pada: row.try_get("dibuat_pada")?,
        diubah_pada: row.try_get("diubah_pada")?,
    })
}

fn validasi_fakultas_input(input: &FakultasInput) -> Result<FakultasInput, Vec<String>> {
    let mut err = Vec::new();
    let nama = input.nama_fakultas.trim().to_string();
    let kode = input.kode_fakultas.trim().to_string();
    if input.fakultas_id <= 0 {
        err.push("ID fakultas (fakultas_id) wajib bilangan bulat positif.".to_string());
    }
    if nama.is_empty() || nama.len() > 150 {
        err.push("Nama fakultas wajib diisi (maksimal 150 karakter).".to_string());
    }
    if kode.is_empty() || kode.len() > 16 {
        err.push("Kode fakultas wajib diisi (maksimal 16 karakter).".to_string());
    }
    if err.is_empty() {
        Ok(FakultasInput {
            fakultas_id: input.fakultas_id,
            nama_fakultas: nama,
            kode_fakultas: kode,
            aktif: input.aktif,
        })
    } else {
        Err(err)
    }
}

async fn resolve_fakultas_tx(
    tx: &mut Transaction<'_, Postgres>,
    fakultas_id: Option<i32>,
    fakultas_text: &str,
) -> Result<(Option<i32>, String), AppError> {
    if let Some(fid) = fakultas_id {
        let row = sqlx::query(
            "SELECT fakultas_id, nama_fakultas FROM fakultas WHERE fakultas_id = $1",
        )
        .bind(fid)
        .fetch_optional(&mut **tx)
        .await?;
        let Some(row) = row else {
            return Err(AppError::validation(
                "Referensi fakultas tidak ditemukan.",
                vec![format!("Fakultas dengan ID {fid} tidak terdaftar pada tabel referensi.")],
            ));
        };
        let nama: String = row.try_get("nama_fakultas")?;
        return Ok((Some(fid), nama));
    }

    let trimmed = fakultas_text.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation(
            "Data program studi tidak valid.",
            vec!["Fakultas wajib dipilih atau diisi.".to_string()],
        ));
    }

    if let Ok(fid_num) = trimmed.parse::<i32>() {
        if let Some(row) = sqlx::query(
            "SELECT fakultas_id, nama_fakultas FROM fakultas WHERE fakultas_id = $1",
        )
        .bind(fid_num)
        .fetch_optional(&mut **tx)
        .await?
        {
            let fid: i32 = row.try_get("fakultas_id")?;
            let nama: String = row.try_get("nama_fakultas")?;
            return Ok((Some(fid), nama));
        }
    }

    let tanpa_awalan = trimmed
        .strip_prefix("Fakultas ")
        .or_else(|| trimmed.strip_prefix("fakultas "))
        .or_else(|| trimmed.strip_prefix("FAKULTAS "))
        .unwrap_or(trimmed)
        .trim();

    let alias_nama = match tanpa_awalan.to_ascii_uppercase().as_str() {
        "FH" => Some("HUKUM"),
        "FEB" => Some("EKONOMI DAN BISNIS"),
        "FAPERTA" => Some("PERTANIAN"),
        "FT" => Some("TEKNIK"),
        "FISIP" => Some("ILMU SOSIAL DAN ILMU POLITIK"),
        "FKIP" => Some("KEGURUAN DAN ILMU PENDIDIKAN"),
        "FAHUTAN" => Some("KEHUTANAN"),
        "FMIPA" | "MIPA" => Some("MATEMATIKA DAN ILMU PENGETAHUAN ALAM"),
        "FK" => Some("KEDOKTERAN"),
        _ => None,
    };

    let matched = if let Some(nama_kanonik) = alias_nama {
        sqlx::query(
            "SELECT fakultas_id, nama_fakultas
             FROM fakultas
             WHERE LOWER(TRIM(nama_fakultas)) = LOWER($1)
             LIMIT 1",
        )
        .bind(nama_kanonik)
        .fetch_optional(&mut **tx)
        .await?
    } else {
        sqlx::query(
            "SELECT fakultas_id, nama_fakultas
             FROM fakultas
             WHERE LOWER(TRIM(nama_fakultas)) = LOWER($1)
                OR LOWER(TRIM(kode_fakultas)) = LOWER($2)
             LIMIT 1",
        )
        .bind(tanpa_awalan)
        .bind(trimmed)
        .fetch_optional(&mut **tx)
        .await?
    };

    if let Some(row) = matched {
        let fid: i32 = row.try_get("fakultas_id")?;
        let nama: String = row.try_get("nama_fakultas")?;
        Ok((Some(fid), nama))
    } else {
        Ok((None, trimmed.to_string()))
    }
}

async fn fetch_prodi_by_id_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<ProgramStudiDto>, AppError> {
    let sql = format!("{SELECT_PRODI_BASE} WHERE ps.id = $1");
    let row = sqlx::query(&sql).bind(id).fetch_optional(&mut **tx).await?;
    row.as_ref().map(row_to_prodi_dto).transpose()
}

fn row_to_mapel_dto(row: &sqlx::postgres::PgRow) -> Result<MataPelajaranDto, AppError> {
    let status_tka_str: String = row.try_get("status_tka")?;
    Ok(MataPelajaranDto {
        kode_mapel: row.try_get("kode_mapel")?,
        nama_mapel: row.try_get("nama_mapel")?,
        kelompok: row.try_get("kelompok")?,
        status_tka: StatusTkaMapel::dari_str(&status_tka_str).unwrap_or_default(),
        aktif: row.try_get("aktif")?,
        is_contoh: row.try_get("is_contoh")?,
        dibuat_pada: row.try_get("dibuat_pada")?,
        diubah_pada: row.try_get("diubah_pada")?,
    })
}

const MAPEL_LABEL_MAP: &[(&str, &str)] = &[
    ("kode_mapel", "Kode Mata Pelajaran"),
    ("nama_mapel", "Nama Mata Pelajaran"),
    ("kelompok", "Kelompok"),
    ("status_tka", "Status TKA"),
    ("aktif", "Status Aktif"),
];

fn validasi_prodi_input(input: &ProgramStudiInput) -> Result<ProgramStudiInput, Vec<String>> {
    let mut err = Vec::new();
    let kode = input.kode_prodi.trim().to_string();
    let nama = input.nama_prodi.trim().to_string();
    let jenjang = input.jenjang.trim().to_string();
    let fakultas = input.fakultas.trim().to_string();
    if kode.is_empty() || kode.len() > 32 {
        err.push("Kode program studi wajib diisi (maksimal 32 karakter).".to_string());
    }
    if nama.is_empty() || nama.len() > 150 {
        err.push("Nama program studi wajib diisi (maksimal 150 karakter).".to_string());
    }
    if jenjang.is_empty() || jenjang.len() > 20 {
        err.push("Jenjang wajib diisi (maksimal 20 karakter).".to_string());
    }
    if (fakultas.is_empty() && input.fakultas_id.is_none()) || fakultas.len() > 150 {
        err.push("Fakultas wajib diisi (maksimal 150 karakter).".to_string());
    }
    if err.is_empty() {
        Ok(ProgramStudiInput {
            kode_prodi: kode,
            nama_prodi: nama,
            jenjang,
            fakultas,
            fakultas_id: input.fakultas_id,
            aktif: input.aktif,
        })
    } else {
        Err(err)
    }
}

fn validasi_mapel_input(input: &MataPelajaranInput) -> Result<MataPelajaranInput, Vec<String>> {
    let mut err = Vec::new();
    let kode = input.kode_mapel.trim().to_string();
    let nama = input.nama_mapel.trim().to_string();
    let kelompok = input
        .kelompok
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if kode.is_empty() || kode.len() > 32 {
        err.push("Kode mata pelajaran wajib diisi (maksimal 32 karakter).".to_string());
    }
    if nama.is_empty() || nama.len() > 150 {
        err.push("Nama mata pelajaran wajib diisi (maksimal 150 karakter).".to_string());
    }
    if err.is_empty() {
        Ok(MataPelajaranInput {
            kode_mapel: kode,
            nama_mapel: nama,
            kelompok,
            status_tka: input.status_tka,
            aktif: input.aktif,
        })
    } else {
        Err(err)
    }
}

pub async fn list_fakultas(
    PenggunaTerautentikasi(_user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Query(q): Query<ReferensiQuery>,
) -> Result<Json<Vec<FakultasDto>>, AppError> {
    let aktif_only = q.aktif_only.unwrap_or(false);
    let mut items = if let Some(cached) = state.cache.get_fakultas() {
        cached
    } else {
        let rows = sqlx::query(
            "SELECT f.fakultas_id, f.nama_fakultas, f.kode_fakultas, f.aktif,
                    d.nama AS nama_dekan, d.nip AS nip_dekan,
                    f.dibuat_pada, f.diubah_pada
             FROM fakultas f
             LEFT JOIN LATERAL (
                 SELECT p.nama, p.nip
                 FROM pengguna p
                 WHERE p.fakultas_id = f.fakultas_id
                   AND p.peran = 'dekan'
                   AND p.aktif = TRUE
                 ORDER BY p.is_contoh ASC, p.diubah_pada DESC
                 LIMIT 1
             ) d ON TRUE
             ORDER BY f.fakultas_id ASC",
        )
        .fetch_all(&state.pool)
        .await?;

        let all = rows
            .iter()
            .map(row_to_fakultas_dto)
            .collect::<Result<Vec<_>, _>>()?;
        state.cache.put_fakultas(all.clone());
        all
    };

    if aktif_only {
        items.retain(|f| f.aktif);
    }
    Ok(Json(items))
}

pub async fn create_fakultas(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Json(input): Json<FakultasInput>,
) -> Result<(StatusCode, Json<FakultasDto>), AppError> {
    let valid = validasi_fakultas_input(&input)
        .map_err(|r| AppError::validation("Data fakultas tidak valid.", r))?;

    let mut tx = state.pool.begin().await?;
    let row = sqlx::query(
        "INSERT INTO fakultas (fakultas_id, nama_fakultas, kode_fakultas, aktif)
         VALUES ($1, $2, $3, $4)
         RETURNING fakultas_id, nama_fakultas, kode_fakultas, aktif, dibuat_pada, diubah_pada",
    )
    .bind(valid.fakultas_id)
    .bind(&valid.nama_fakultas)
    .bind(&valid.kode_fakultas)
    .bind(valid.aktif)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_fakultas_dto(&row)?;
    let sesudah = serde_json::to_value(&valid).unwrap_or(Value::Null);
    let perubahan = hitung_perubahan(&json!({}), &sesudah, FAKULTAS_LABEL_MAP);
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "fakultas",
            record_id: &dto.fakultas_id.to_string(),
            aksi: AksiLog::Tambah,
            pelaku: &admin,
            data_sebelum: None,
            data_sesudah: Some(&sesudah),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_fakultas();
    state.cache.invalidate_prodi();
    state.cache.clear_sessions();
    Ok((StatusCode::CREATED, Json(dto)))
}

pub async fn update_fakultas(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(fakultas_id): Path<i32>,
    Json(input): Json<FakultasInput>,
) -> Result<Json<FakultasDto>, AppError> {
    let valid = validasi_fakultas_input(&FakultasInput {
        fakultas_id,
        nama_fakultas: input.nama_fakultas,
        kode_fakultas: input.kode_fakultas,
        aktif: input.aktif,
    })
    .map_err(|r| AppError::validation("Data fakultas tidak valid.", r))?;

    let mut tx = state.pool.begin().await?;
    let before_row = sqlx::query(
        "SELECT fakultas_id, nama_fakultas, kode_fakultas, aktif, dibuat_pada, diubah_pada
         FROM fakultas WHERE fakultas_id = $1",
    )
    .bind(fakultas_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(before_row) = before_row else {
        return Err(AppError::not_found("Fakultas tidak ditemukan."));
    };
    let sebelum_dto = row_to_fakultas_dto(&before_row)?;

    let row = sqlx::query(
        "UPDATE fakultas
         SET nama_fakultas = $1, kode_fakultas = $2, aktif = $3, diubah_pada = now()
         WHERE fakultas_id = $4
         RETURNING fakultas_id, nama_fakultas, kode_fakultas, aktif, dibuat_pada, diubah_pada",
    )
    .bind(&valid.nama_fakultas)
    .bind(&valid.kode_fakultas)
    .bind(valid.aktif)
    .bind(fakultas_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE program_studi
         SET fakultas = $1, diubah_pada = now()
         WHERE fakultas_id = $2",
    )
    .bind(&valid.nama_fakultas)
    .bind(fakultas_id)
    .execute(&mut *tx)
    .await?;

    let dto = row_to_fakultas_dto(&row)?;
    let sebelum_val = json!({
        "fakultas_id": sebelum_dto.fakultas_id,
        "nama_fakultas": sebelum_dto.nama_fakultas,
        "kode_fakultas": sebelum_dto.kode_fakultas,
        "aktif": sebelum_dto.aktif,
    });
    let sesudah_val = serde_json::to_value(&valid).unwrap_or(Value::Null);
    let perubahan = hitung_perubahan(&sebelum_val, &sesudah_val, FAKULTAS_LABEL_MAP);

    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "fakultas",
            record_id: &fakultas_id.to_string(),
            aksi: AksiLog::Ubah,
            pelaku: &admin,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: Some(&sesudah_val),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_fakultas();
    state.cache.invalidate_prodi();
    state.cache.clear_sessions();
    Ok(Json(dto))
}

pub async fn delete_fakultas(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(fakultas_id): Path<i32>,
) -> Result<StatusCode, AppError> {
    let mut tx = state.pool.begin().await?;
    let before_row = sqlx::query(
        "SELECT fakultas_id, nama_fakultas, kode_fakultas, aktif, dibuat_pada, diubah_pada
         FROM fakultas WHERE fakultas_id = $1",
    )
    .bind(fakultas_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(before_row) = before_row else {
        return Err(AppError::not_found("Fakultas tidak ditemukan."));
    };
    let sebelum_dto = row_to_fakultas_dto(&before_row)?;

    sqlx::query("DELETE FROM fakultas WHERE fakultas_id = $1")
        .bind(fakultas_id)
        .execute(&mut *tx)
        .await?;

    let sebelum_val = json!({
        "fakultas_id": sebelum_dto.fakultas_id,
        "nama_fakultas": sebelum_dto.nama_fakultas,
        "kode_fakultas": sebelum_dto.kode_fakultas,
        "aktif": sebelum_dto.aktif,
    });
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "fakultas",
            record_id: &fakultas_id.to_string(),
            aksi: AksiLog::Hapus,
            pelaku: &admin,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: None,
            daftar_perubahan: &[],
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_fakultas();
    state.cache.invalidate_prodi();
    state.cache.clear_sessions();
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_jurusan_smk(
    PenggunaTerautentikasi(_user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Query(q): Query<ReferensiQuery>,
) -> Result<Json<Vec<JurusanSmkDto>>, AppError> {
    let aktif_only = q.aktif_only.unwrap_or(false);
    let mut items = if let Some(cached) = state.cache.get_jurusan_smk() {
        cached
    } else {
        let rows = sqlx::query(
            "SELECT jurusan_smk_id, nama_jurusan, aktif, dibuat_pada, diubah_pada
             FROM jurusan_smk
             ORDER BY jurusan_smk_id ASC",
        )
        .fetch_all(&state.pool)
        .await?;

        let all = rows
            .iter()
            .map(row_to_jurusan_smk_dto)
            .collect::<Result<Vec<_>, _>>()?;
        state.cache.put_jurusan_smk(all.clone());
        all
    };

    if aktif_only {
        items.retain(|j| j.aktif);
    }
    Ok(Json(items))
}

pub async fn create_jurusan_smk(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Json(input): Json<JurusanSmkInput>,
) -> Result<(StatusCode, Json<JurusanSmkDto>), AppError> {
    let valid = validasi_jurusan_smk_input(&input)
        .map_err(|r| AppError::validation("Data jurusan SMK tidak valid.", r))?;

    let mut tx = state.pool.begin().await?;
    let row = sqlx::query(
        "INSERT INTO jurusan_smk (jurusan_smk_id, nama_jurusan, aktif)
         VALUES ($1, $2, $3)
         RETURNING jurusan_smk_id, nama_jurusan, aktif, dibuat_pada, diubah_pada",
    )
    .bind(valid.jurusan_smk_id)
    .bind(&valid.nama_jurusan)
    .bind(valid.aktif)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_jurusan_smk_dto(&row)?;
    let sesudah = serde_json::to_value(&valid).unwrap_or(Value::Null);
    let perubahan = hitung_perubahan(&json!({}), &sesudah, JURUSAN_SMK_LABEL_MAP);
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "jurusan_smk",
            record_id: &dto.jurusan_smk_id.to_string(),
            aksi: AksiLog::Tambah,
            pelaku: &admin,
            data_sebelum: None,
            data_sesudah: Some(&sesudah),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_jurusan_smk();
    Ok((StatusCode::CREATED, Json(dto)))
}

pub async fn update_jurusan_smk(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(jurusan_smk_id): Path<i32>,
    Json(input): Json<JurusanSmkInput>,
) -> Result<Json<JurusanSmkDto>, AppError> {
    let valid = validasi_jurusan_smk_input(&JurusanSmkInput {
        jurusan_smk_id,
        nama_jurusan: input.nama_jurusan,
        aktif: input.aktif,
    })
    .map_err(|r| AppError::validation("Data jurusan SMK tidak valid.", r))?;

    let mut tx = state.pool.begin().await?;
    let before_row = sqlx::query(
        "SELECT jurusan_smk_id, nama_jurusan, aktif, dibuat_pada, diubah_pada
         FROM jurusan_smk WHERE jurusan_smk_id = $1",
    )
    .bind(jurusan_smk_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(before_row) = before_row else {
        return Err(AppError::not_found("Jurusan SMK tidak ditemukan."));
    };
    let sebelum_dto = row_to_jurusan_smk_dto(&before_row)?;

    let row = sqlx::query(
        "UPDATE jurusan_smk
         SET nama_jurusan = $1, aktif = $2, diubah_pada = now()
         WHERE jurusan_smk_id = $3
         RETURNING jurusan_smk_id, nama_jurusan, aktif, dibuat_pada, diubah_pada",
    )
    .bind(&valid.nama_jurusan)
    .bind(valid.aktif)
    .bind(jurusan_smk_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE pemetaan_mapel
         SET jurusan_smk = $1, diubah_pada = now()
         WHERE jurusan_smk_id = $2",
    )
    .bind(&valid.nama_jurusan)
    .bind(jurusan_smk_id)
    .execute(&mut *tx)
    .await?;

    let dto = row_to_jurusan_smk_dto(&row)?;
    let sebelum_val = json!({
        "jurusan_smk_id": sebelum_dto.jurusan_smk_id,
        "nama_jurusan": sebelum_dto.nama_jurusan,
        "aktif": sebelum_dto.aktif,
    });
    let sesudah_val = serde_json::to_value(&valid).unwrap_or(Value::Null);
    let perubahan = hitung_perubahan(&sebelum_val, &sesudah_val, JURUSAN_SMK_LABEL_MAP);

    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "jurusan_smk",
            record_id: &jurusan_smk_id.to_string(),
            aksi: AksiLog::Ubah,
            pelaku: &admin,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: Some(&sesudah_val),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_jurusan_smk();
    Ok(Json(dto))
}

pub async fn delete_jurusan_smk(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(jurusan_smk_id): Path<i32>,
) -> Result<StatusCode, AppError> {
    let mut tx = state.pool.begin().await?;
    let before_row = sqlx::query(
        "SELECT jurusan_smk_id, nama_jurusan, aktif, dibuat_pada, diubah_pada
         FROM jurusan_smk WHERE jurusan_smk_id = $1",
    )
    .bind(jurusan_smk_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(before_row) = before_row else {
        return Err(AppError::not_found("Jurusan SMK tidak ditemukan."));
    };
    let sebelum_dto = row_to_jurusan_smk_dto(&before_row)?;

    let sedang_dipakai: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM pemetaan_mapel WHERE jurusan_smk_id = $1)",
    )
    .bind(jurusan_smk_id)
    .fetch_one(&mut *tx)
    .await?;
    if sedang_dipakai {
        return Err(AppError::conflict(
            "Jurusan SMK masih digunakan pada data pemetaan sehingga tidak dapat dihapus.",
        ));
    }

    sqlx::query("DELETE FROM jurusan_smk WHERE jurusan_smk_id = $1")
        .bind(jurusan_smk_id)
        .execute(&mut *tx)
        .await?;

    let sebelum_val = json!({
        "jurusan_smk_id": sebelum_dto.jurusan_smk_id,
        "nama_jurusan": sebelum_dto.nama_jurusan,
        "aktif": sebelum_dto.aktif,
    });
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "jurusan_smk",
            record_id: &jurusan_smk_id.to_string(),
            aksi: AksiLog::Hapus,
            pelaku: &admin,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: None,
            daftar_perubahan: &[],
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_jurusan_smk();
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_prodi(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Query(q): Query<ReferensiQuery>,
) -> Result<Json<Vec<ProgramStudiDto>>, AppError> {
    if user.peran != Peran::Administrator && user.fakultas_id.is_none() {
        return Ok(Json(Vec::new()));
    }
    let aktif_only = q.aktif_only.unwrap_or(false);
    let batas_fakultas = if user.peran == Peran::Administrator {
        None
    } else {
        user.fakultas_id
    };

    let mut items = if let Some(cached) = state.cache.get_prodi() {
        cached
    } else {
        let sql = format!(
            "{SELECT_PRODI_BASE}
             ORDER BY ps.kode_prodi ASC, ps.nama_prodi ASC"
        );
        let rows = sqlx::query(&sql).fetch_all(&state.pool).await?;
        let all = rows
            .iter()
            .map(row_to_prodi_dto)
            .collect::<Result<Vec<_>, _>>()?;
        state.cache.put_prodi(all.clone());
        all
    };

    if aktif_only {
        items.retain(|p| p.aktif);
    }
    if let Some(fid) = batas_fakultas {
        items.retain(|p| p.fakultas_id == Some(fid));
    }
    Ok(Json(items))
}

pub async fn list_mapel(
    PenggunaTerautentikasi(_user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Query(q): Query<ReferensiQuery>,
) -> Result<Json<Vec<MataPelajaranDto>>, AppError> {
    let aktif_only = q.aktif_only.unwrap_or(false);
    let mut items = if let Some(cached) = state.cache.get_mapel() {
        cached
    } else {
        let rows = sqlx::query(
            "SELECT kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh, dibuat_pada, diubah_pada
             FROM mata_pelajaran
             ORDER BY nama_mapel ASC, kode_mapel ASC",
        )
        .fetch_all(&state.pool)
        .await?;
        let all = rows
            .iter()
            .map(row_to_mapel_dto)
            .collect::<Result<Vec<_>, _>>()?;
        state.cache.put_mapel(all.clone());
        all
    };

    if aktif_only {
        items.retain(|m| m.aktif);
    }
    Ok(Json(items))
}

pub async fn create_prodi(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Json(input): Json<ProgramStudiInput>,
) -> Result<(StatusCode, Json<ProgramStudiDto>), AppError> {
    let valid = validasi_prodi_input(&input)
        .map_err(|r| AppError::validation("Data program studi tidak valid.", r))?;

    let mut tx = state.pool.begin().await?;
    let (resolved_fakultas_id, resolved_fakultas_nama) =
        resolve_fakultas_tx(&mut tx, valid.fakultas_id, &valid.fakultas).await?;

    let inserted_id: Uuid = sqlx::query_scalar(
        "INSERT INTO program_studi (kode_prodi, nama_prodi, jenjang, fakultas, fakultas_id, aktif, is_contoh)
         VALUES ($1, $2, $3, $4, $5, $6, FALSE)
         RETURNING id",
    )
    .bind(&valid.kode_prodi)
    .bind(&valid.nama_prodi)
    .bind(&valid.jenjang)
    .bind(&resolved_fakultas_nama)
    .bind(resolved_fakultas_id)
    .bind(valid.aktif)
    .fetch_one(&mut *tx)
    .await?;

    let dto = fetch_prodi_by_id_tx(&mut tx, inserted_id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat program studi yang baru dibuat."))?;
    let sesudah = json!({
        "kode_prodi": dto.kode_prodi,
        "nama_prodi": dto.nama_prodi,
        "jenjang": dto.jenjang,
        "fakultas_id": dto.fakultas_id,
        "fakultas": dto.fakultas,
        "aktif": dto.aktif,
    });
    let perubahan = hitung_perubahan(&json!({}), &sesudah, PRODI_LABEL_MAP);
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "program_studi",
            record_id: &dto.id.to_string(),
            aksi: AksiLog::Tambah,
            pelaku: &admin,
            data_sebelum: None,
            data_sesudah: Some(&sesudah),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_prodi();
    Ok((StatusCode::CREATED, Json(dto)))
}

pub async fn update_prodi(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ProgramStudiInput>,
) -> Result<Json<ProgramStudiDto>, AppError> {
    let valid = validasi_prodi_input(&input)
        .map_err(|r| AppError::validation("Data program studi tidak valid.", r))?;

    let mut tx = state.pool.begin().await?;
    let Some(sebelum_dto) = fetch_prodi_by_id_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Program studi tidak ditemukan."));
    };

    let (resolved_fakultas_id, resolved_fakultas_nama) =
        resolve_fakultas_tx(&mut tx, valid.fakultas_id, &valid.fakultas).await?;

    sqlx::query(
        "UPDATE program_studi
         SET kode_prodi = $1, nama_prodi = $2, jenjang = $3, fakultas = $4, fakultas_id = $5, aktif = $6, diubah_pada = now()
         WHERE id = $7",
    )
    .bind(&valid.kode_prodi)
    .bind(&valid.nama_prodi)
    .bind(&valid.jenjang)
    .bind(&resolved_fakultas_nama)
    .bind(resolved_fakultas_id)
    .bind(valid.aktif)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    let dto = fetch_prodi_by_id_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat program studi setelah pembaruan."))?;
    let sebelum_val = json!({
        "kode_prodi": sebelum_dto.kode_prodi,
        "nama_prodi": sebelum_dto.nama_prodi,
        "jenjang": sebelum_dto.jenjang,
        "fakultas_id": sebelum_dto.fakultas_id,
        "fakultas": sebelum_dto.fakultas,
        "aktif": sebelum_dto.aktif,
    });
    let sesudah_val = json!({
        "kode_prodi": dto.kode_prodi,
        "nama_prodi": dto.nama_prodi,
        "jenjang": dto.jenjang,
        "fakultas_id": dto.fakultas_id,
        "fakultas": dto.fakultas,
        "aktif": dto.aktif,
    });
    let perubahan = hitung_perubahan(&sebelum_val, &sesudah_val, PRODI_LABEL_MAP);

    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "program_studi",
            record_id: &id.to_string(),
            aksi: AksiLog::Ubah,
            pelaku: &admin,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: Some(&sesudah_val),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_prodi();
    Ok(Json(dto))
}

pub async fn delete_prodi(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut tx = state.pool.begin().await?;
    let Some(sebelum_dto) = fetch_prodi_by_id_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Program studi tidak ditemukan."));
    };

    sqlx::query("DELETE FROM program_studi WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let sebelum_val = json!({
        "kode_prodi": sebelum_dto.kode_prodi,
        "nama_prodi": sebelum_dto.nama_prodi,
        "jenjang": sebelum_dto.jenjang,
        "fakultas_id": sebelum_dto.fakultas_id,
        "fakultas": sebelum_dto.fakultas,
        "aktif": sebelum_dto.aktif,
    });
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "program_studi",
            record_id: &id.to_string(),
            aksi: AksiLog::Hapus,
            pelaku: &admin,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: None,
            daftar_perubahan: &[],
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_prodi();
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_mapel(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Json(input): Json<MataPelajaranInput>,
) -> Result<(StatusCode, Json<MataPelajaranDto>), AppError> {
    let valid = validasi_mapel_input(&input)
        .map_err(|r| AppError::validation("Data mata pelajaran tidak valid.", r))?;

    let mut tx = state.pool.begin().await?;
    let row = sqlx::query(
        "INSERT INTO mata_pelajaran (kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh)
         VALUES ($1, $2, $3, $4, $5, FALSE)
         RETURNING kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh, dibuat_pada, diubah_pada",
    )
    .bind(&valid.kode_mapel)
    .bind(&valid.nama_mapel)
    .bind(valid.kelompok.as_deref())
    .bind(valid.status_tka.as_str())
    .bind(valid.aktif)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_mapel_dto(&row)?;
    let sesudah = json!({
        "kode_mapel": dto.kode_mapel,
        "nama_mapel": dto.nama_mapel,
        "kelompok": dto.kelompok,
        "status_tka": dto.status_tka.label_id(),
        "aktif": dto.aktif,
    });
    let perubahan = hitung_perubahan(&json!({}), &sesudah, MAPEL_LABEL_MAP);
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "mata_pelajaran",
            record_id: &dto.kode_mapel,
            aksi: AksiLog::Tambah,
            pelaku: &admin,
            data_sebelum: None,
            data_sesudah: Some(&sesudah),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_mapel();
    Ok((StatusCode::CREATED, Json(dto)))
}

pub async fn update_mapel(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(kode): Path<String>,
    Json(input): Json<MataPelajaranInput>,
) -> Result<Json<MataPelajaranDto>, AppError> {
    let valid = validasi_mapel_input(&input)
        .map_err(|r| AppError::validation("Data mata pelajaran tidak valid.", r))?;

    let mut tx = state.pool.begin().await?;
    let before_row = sqlx::query(
        "SELECT kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh, dibuat_pada, diubah_pada
         FROM mata_pelajaran WHERE kode_mapel = $1",
    )
    .bind(&kode)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(before_row) = before_row else {
        return Err(AppError::not_found("Mata pelajaran tidak ditemukan."));
    };
    let sebelum_dto = row_to_mapel_dto(&before_row)?;

    let row = sqlx::query(
        "UPDATE mata_pelajaran
         SET nama_mapel = $1, kelompok = $2, status_tka = $3, aktif = $4, diubah_pada = now()
         WHERE kode_mapel = $5
         RETURNING kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh, dibuat_pada, diubah_pada",
    )
    .bind(&valid.nama_mapel)
    .bind(valid.kelompok.as_deref())
    .bind(valid.status_tka.as_str())
    .bind(valid.aktif)
    .bind(&kode)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_mapel_dto(&row)?;
    let sebelum_val = json!({
        "kode_mapel": sebelum_dto.kode_mapel,
        "nama_mapel": sebelum_dto.nama_mapel,
        "kelompok": sebelum_dto.kelompok,
        "status_tka": sebelum_dto.status_tka.label_id(),
        "aktif": sebelum_dto.aktif,
    });
    let sesudah_val = json!({
        "kode_mapel": dto.kode_mapel,
        "nama_mapel": dto.nama_mapel,
        "kelompok": dto.kelompok,
        "status_tka": dto.status_tka.label_id(),
        "aktif": dto.aktif,
    });
    let perubahan = hitung_perubahan(&sebelum_val, &sesudah_val, MAPEL_LABEL_MAP);

    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "mata_pelajaran",
            record_id: &dto.kode_mapel,
            aksi: AksiLog::Ubah,
            pelaku: &admin,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: Some(&sesudah_val),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_mapel();
    Ok(Json(dto))
}

pub async fn delete_mapel(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(kode): Path<String>,
) -> Result<StatusCode, AppError> {
    let mut tx = state.pool.begin().await?;
    let before_row = sqlx::query(
        "SELECT kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh, dibuat_pada, diubah_pada
         FROM mata_pelajaran WHERE kode_mapel = $1",
    )
    .bind(&kode)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(before_row) = before_row else {
        return Err(AppError::not_found("Mata pelajaran tidak ditemukan."));
    };
    let sebelum_dto = row_to_mapel_dto(&before_row)?;

    sqlx::query("DELETE FROM mata_pelajaran WHERE kode_mapel = $1")
        .bind(&kode)
        .execute(&mut *tx)
        .await?;

    let sebelum_val = json!({
        "kode_mapel": sebelum_dto.kode_mapel,
        "nama_mapel": sebelum_dto.nama_mapel,
        "kelompok": sebelum_dto.kelompok,
        "status_tka": sebelum_dto.status_tka.label_id(),
        "aktif": sebelum_dto.aktif,
    });
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "mata_pelajaran",
            record_id: &kode,
            aksi: AksiLog::Hapus,
            pelaku: &admin,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: None,
            daftar_perubahan: &[],
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_mapel();
    Ok(StatusCode::NO_CONTENT)
}

pub async fn import_mapel(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Json(req): Json<ImporReferensiRequest>,
) -> Result<Json<ImporReferensiResponse>, AppError> {
    let parsed = parse_csv_mata_pelajaran(&req.isi_csv);
    if !parsed.galat.is_empty() {
        let rincian = parsed
            .galat
            .into_iter()
            .map(|g| format!("Baris {}: {}", g.nomor_baris, g.pesan))
            .collect();
        return Err(AppError::validation(
            "Impor mata pelajaran dibatalkan karena berkas CSV memuat baris tidak valid.",
            rincian,
        ));
    }

    let mut tx = state.pool.begin().await?;
    let kode_lower: Vec<String> = parsed
        .valid
        .iter()
        .map(|i| i.kode_mapel.trim().to_ascii_lowercase())
        .collect();
    let nama_lower: Vec<String> = parsed
        .valid
        .iter()
        .map(|i| i.nama_mapel.trim().to_ascii_lowercase())
        .collect();

    let dup_rows = sqlx::query(
        "SELECT LOWER(TRIM(kode_mapel)) AS kode_l, LOWER(TRIM(nama_mapel)) AS nama_l
         FROM mata_pelajaran
         WHERE LOWER(TRIM(kode_mapel)) = ANY($1) OR LOWER(TRIM(nama_mapel)) = ANY($2)",
    )
    .bind(&kode_lower)
    .bind(&nama_lower)
    .fetch_all(&mut *tx)
    .await?;

    if !dup_rows.is_empty() {
        let existing_kode: HashSet<String> = dup_rows
            .iter()
            .filter_map(|r| r.try_get::<String, _>("kode_l").ok())
            .collect();
        let existing_nama: HashSet<String> = dup_rows
            .iter()
            .filter_map(|r| r.try_get::<String, _>("nama_l").ok())
            .collect();
        for (idx, item) in parsed.valid.iter().enumerate() {
            let nomor_baris = idx + 2;
            if existing_kode.contains(&item.kode_mapel.trim().to_ascii_lowercase())
                || existing_nama.contains(&item.nama_mapel.trim().to_ascii_lowercase())
            {
                return Err(AppError::validation(
                    "Impor dibatalkan (seluruh baris di-rollback) karena ditemukan data duplikat di basis data.",
                    vec![format!(
                        "Baris {nomor_baris}: Kode '{}' atau nama '{}' sudah terdaftar.",
                        item.kode_mapel, item.nama_mapel
                    )],
                ));
            }
        }
    }

    for chunk in parsed.valid.chunks(500) {
        let mut qb = QueryBuilder::<Postgres>::new(
            "INSERT INTO mata_pelajaran (kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh) ",
        );
        qb.push_values(chunk, |mut b, item| {
            b.push_bind(item.kode_mapel.as_str())
                .push_bind(item.nama_mapel.as_str())
                .push_bind(item.kelompok.as_deref())
                .push_bind(item.status_tka.as_str())
                .push_bind(item.aktif)
                .push_bind(false);
        });
        qb.build().execute(&mut *tx).await.map_err(|err| {
            if let sqlx::Error::Database(db_err) = &err {
                if db_err.code().as_deref() == Some("23505") {
                    return AppError::validation(
                        "Impor dibatalkan (seluruh baris di-rollback) karena ditemukan data duplikat di basis data.",
                        vec!["Terdapat kode atau nama mata pelajaran yang sudah terdaftar.".to_string()],
                    );
                }
            }
            AppError::from(err)
        })?;
    }

    let kode_diimpor: Vec<String> = parsed.valid.iter().map(|i| i.kode_mapel.clone()).collect();

    let sesudah_val = json!({
        "jumlah_diimpor": kode_diimpor.len(),
        "kode_mapel": kode_diimpor,
    });
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "mata_pelajaran",
            record_id: "batch_import",
            aksi: AksiLog::Impor,
            pelaku: &admin,
            data_sebelum: None,
            data_sesudah: Some(&sesudah_val),
            daftar_perubahan: &[],
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_mapel();

    let jumlah = parsed.valid.len();
    Ok(Json(ImporReferensiResponse {
        jumlah_diimpor: jumlah,
        pesan: format!("{jumlah} data mata pelajaran berhasil diimpor."),
    }))
}

pub async fn import_prodi(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Json(req): Json<ImporReferensiRequest>,
) -> Result<Json<ImporReferensiResponse>, AppError> {
    let parsed = parse_csv_program_studi(&req.isi_csv);
    if !parsed.galat.is_empty() {
        let rincian = parsed
            .galat
            .into_iter()
            .map(|g| format!("Baris {}: {}", g.nomor_baris, g.pesan))
            .collect();
        return Err(AppError::validation(
            "Impor program studi dibatalkan karena berkas CSV memuat baris tidak valid.",
            rincian,
        ));
    }

    let mut tx = state.pool.begin().await?;
    let kode_lower: Vec<String> = parsed
        .valid
        .iter()
        .map(|i| i.kode_prodi.trim().to_ascii_lowercase())
        .collect();
    let existing_rows = sqlx::query(
        "SELECT LOWER(TRIM(kode_prodi)) AS kode_l FROM program_studi WHERE LOWER(TRIM(kode_prodi)) = ANY($1)",
    )
    .bind(&kode_lower)
    .fetch_all(&mut *tx)
    .await?;
    if !existing_rows.is_empty() {
        let existing_kode: HashSet<String> = existing_rows
            .iter()
            .filter_map(|r| r.try_get::<String, _>("kode_l").ok())
            .collect();
        for (idx, item) in parsed.valid.iter().enumerate() {
            let nomor_baris = idx + 2;
            if existing_kode.contains(&item.kode_prodi.trim().to_ascii_lowercase()) {
                return Err(AppError::validation(
                    "Impor dibatalkan (seluruh baris di-rollback) karena ditemukan kode program studi duplikat di basis data.",
                    vec![format!(
                        "Baris {nomor_baris}: Kode program studi '{}' sudah terdaftar.",
                        item.kode_prodi
                    )],
                ));
            }
        }
    }

    let mut resolved_rows: Vec<(String, String, String, String, Option<i32>, bool)> =
        Vec::with_capacity(parsed.valid.len());
    let mut kode_diimpor = Vec::with_capacity(parsed.valid.len());

    for item in &parsed.valid {
        let (resolved_fakultas_id, resolved_fakultas_nama) =
            resolve_fakultas_tx(&mut tx, item.fakultas_id, &item.fakultas).await?;
        resolved_rows.push((
            item.kode_prodi.clone(),
            item.nama_prodi.clone(),
            item.jenjang.clone(),
            resolved_fakultas_nama,
            resolved_fakultas_id,
            item.aktif,
        ));
        kode_diimpor.push(item.kode_prodi.clone());
    }

    for chunk in resolved_rows.chunks(500) {
        let mut qb = QueryBuilder::<Postgres>::new(
            "INSERT INTO program_studi (kode_prodi, nama_prodi, jenjang, fakultas, fakultas_id, aktif, is_contoh) ",
        );
        qb.push_values(chunk, |mut b, (k, n, j, f_nama, fid, aktif)| {
            b.push_bind(k.as_str())
                .push_bind(n.as_str())
                .push_bind(j.as_str())
                .push_bind(f_nama.as_str())
                .push_bind(*fid)
                .push_bind(*aktif)
                .push_bind(false);
        });
        qb.build().execute(&mut *tx).await.map_err(|err| {
            if let sqlx::Error::Database(db_err) = &err {
                if db_err.code().as_deref() == Some("23505") {
                    return AppError::validation(
                        "Impor dibatalkan (seluruh baris di-rollback) karena ditemukan kode program studi duplikat di basis data.",
                        vec!["Terdapat kode program studi yang sudah terdaftar.".to_string()],
                    );
                }
            }
            AppError::from(err)
        })?;
    }

    let sesudah_val = json!({
        "jumlah_diimpor": kode_diimpor.len(),
        "kode_prodi": kode_diimpor,
    });
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "program_studi",
            record_id: "batch_import",
            aksi: AksiLog::Impor,
            pelaku: &admin,
            data_sebelum: None,
            data_sesudah: Some(&sesudah_val),
            daftar_perubahan: &[],
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.invalidate_prodi();

    let jumlah = parsed.valid.len();
    Ok(Json(ImporReferensiResponse {
        jumlah_diimpor: jumlah,
        pesan: format!("{jumlah} data program studi berhasil diimpor."),
    }))
}

pub async fn template_mapel(_admin: HanyaAdmin) -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"templat_mata_pelajaran.csv\"",
            ),
        ],
        templat_csv_mata_pelajaran(),
    )
}

pub async fn template_prodi(_admin: HanyaAdmin) -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"templat_program_studi.csv\"",
            ),
        ],
        templat_csv_program_studi(),
    )
}
