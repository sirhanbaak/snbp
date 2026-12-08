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
    templat_csv_program_studi, AksiLog, ImporReferensiRequest, ImporReferensiResponse,
    MataPelajaranDto, MataPelajaranInput, ProgramStudiDto, ProgramStudiInput,
};
use sqlx::Row;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct ReferensiQuery {
    pub aktif_only: Option<bool>,
}

const PRODI_LABEL_MAP: &[(&str, &str)] = &[
    ("kode_prodi", "Kode Program Studi"),
    ("nama_prodi", "Nama Program Studi"),
    ("jenjang", "Jenjang"),
    ("fakultas", "Fakultas"),
    ("aktif", "Status Aktif"),
];

const MAPEL_LABEL_MAP: &[(&str, &str)] = &[
    ("kode_mapel", "Kode Mata Pelajaran"),
    ("nama_mapel", "Nama Mata Pelajaran"),
    ("kelompok", "Kelompok"),
    ("aktif", "Status Aktif"),
];

fn row_to_prodi_dto(row: &sqlx::postgres::PgRow) -> Result<ProgramStudiDto, AppError> {
    Ok(ProgramStudiDto {
        id: row.try_get("id")?,
        kode_prodi: row.try_get("kode_prodi")?,
        nama_prodi: row.try_get("nama_prodi")?,
        jenjang: row.try_get("jenjang")?,
        fakultas: row.try_get("fakultas")?,
        aktif: row.try_get("aktif")?,
        is_contoh: row.try_get("is_contoh")?,
        dibuat_pada: row.try_get("dibuat_pada")?,
        diubah_pada: row.try_get("diubah_pada")?,
    })
}

fn row_to_mapel_dto(row: &sqlx::postgres::PgRow) -> Result<MataPelajaranDto, AppError> {
    Ok(MataPelajaranDto {
        kode_mapel: row.try_get("kode_mapel")?,
        nama_mapel: row.try_get("nama_mapel")?,
        kelompok: row.try_get("kelompok")?,
        aktif: row.try_get("aktif")?,
        is_contoh: row.try_get("is_contoh")?,
        dibuat_pada: row.try_get("dibuat_pada")?,
        diubah_pada: row.try_get("diubah_pada")?,
    })
}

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
    if fakultas.is_empty() || fakultas.len() > 150 {
        err.push("Fakultas wajib diisi (maksimal 150 karakter).".to_string());
    }
    if err.is_empty() {
        Ok(ProgramStudiInput {
            kode_prodi: kode,
            nama_prodi: nama,
            jenjang,
            fakultas,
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
            aktif: input.aktif,
        })
    } else {
        Err(err)
    }
}

pub async fn list_prodi(
    PenggunaTerautentikasi(_user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Query(q): Query<ReferensiQuery>,
) -> Result<Json<Vec<ProgramStudiDto>>, AppError> {
    let aktif_only = q.aktif_only.unwrap_or(false);
    let rows = sqlx::query(
        "SELECT id, kode_prodi, nama_prodi, jenjang, fakultas, aktif, is_contoh, dibuat_pada, diubah_pada
         FROM program_studi
         WHERE ($1 = FALSE OR aktif = TRUE)
         ORDER BY nama_prodi ASC, kode_prodi ASC",
    )
    .bind(aktif_only)
    .fetch_all(&state.pool)
    .await?;

    rows.iter()
        .map(row_to_prodi_dto)
        .collect::<Result<Vec<_>, _>>()
        .map(Json)
}

pub async fn list_mapel(
    PenggunaTerautentikasi(_user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Query(q): Query<ReferensiQuery>,
) -> Result<Json<Vec<MataPelajaranDto>>, AppError> {
    let aktif_only = q.aktif_only.unwrap_or(false);
    let rows = sqlx::query(
        "SELECT kode_mapel, nama_mapel, kelompok, aktif, is_contoh, dibuat_pada, diubah_pada
         FROM mata_pelajaran
         WHERE ($1 = FALSE OR aktif = TRUE)
         ORDER BY nama_mapel ASC, kode_mapel ASC",
    )
    .bind(aktif_only)
    .fetch_all(&state.pool)
    .await?;

    rows.iter()
        .map(row_to_mapel_dto)
        .collect::<Result<Vec<_>, _>>()
        .map(Json)
}

pub async fn create_prodi(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Json(input): Json<ProgramStudiInput>,
) -> Result<(StatusCode, Json<ProgramStudiDto>), AppError> {
    let valid = validasi_prodi_input(&input)
        .map_err(|r| AppError::validation("Data program studi tidak valid.", r))?;

    let mut tx = state.pool.begin().await?;
    let row = sqlx::query(
        "INSERT INTO program_studi (kode_prodi, nama_prodi, jenjang, fakultas, aktif, is_contoh)
         VALUES ($1, $2, $3, $4, $5, FALSE)
         RETURNING id, kode_prodi, nama_prodi, jenjang, fakultas, aktif, is_contoh, dibuat_pada, diubah_pada",
    )
    .bind(&valid.kode_prodi)
    .bind(&valid.nama_prodi)
    .bind(&valid.jenjang)
    .bind(&valid.fakultas)
    .bind(valid.aktif)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_prodi_dto(&row)?;
    let sesudah = serde_json::to_value(&valid).unwrap_or(Value::Null);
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
    let before_row = sqlx::query(
        "SELECT id, kode_prodi, nama_prodi, jenjang, fakultas, aktif, is_contoh, dibuat_pada, diubah_pada
         FROM program_studi WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(before_row) = before_row else {
        return Err(AppError::not_found("Program studi tidak ditemukan."));
    };
    let sebelum_dto = row_to_prodi_dto(&before_row)?;

    let row = sqlx::query(
        "UPDATE program_studi
         SET kode_prodi = $1, nama_prodi = $2, jenjang = $3, fakultas = $4, aktif = $5, diubah_pada = now()
         WHERE id = $6
         RETURNING id, kode_prodi, nama_prodi, jenjang, fakultas, aktif, is_contoh, dibuat_pada, diubah_pada",
    )
    .bind(&valid.kode_prodi)
    .bind(&valid.nama_prodi)
    .bind(&valid.jenjang)
    .bind(&valid.fakultas)
    .bind(valid.aktif)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_prodi_dto(&row)?;
    let sebelum_val = json!({
        "kode_prodi": sebelum_dto.kode_prodi,
        "nama_prodi": sebelum_dto.nama_prodi,
        "jenjang": sebelum_dto.jenjang,
        "fakultas": sebelum_dto.fakultas,
        "aktif": sebelum_dto.aktif,
    });
    let sesudah_val = serde_json::to_value(&valid).unwrap_or(Value::Null);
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
    Ok(Json(dto))
}

pub async fn delete_prodi(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut tx = state.pool.begin().await?;
    let before_row = sqlx::query(
        "SELECT id, kode_prodi, nama_prodi, jenjang, fakultas, aktif, is_contoh, dibuat_pada, diubah_pada
         FROM program_studi WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(before_row) = before_row else {
        return Err(AppError::not_found("Program studi tidak ditemukan."));
    };
    let sebelum_dto = row_to_prodi_dto(&before_row)?;

    sqlx::query("DELETE FROM program_studi WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let sebelum_val = json!({
        "kode_prodi": sebelum_dto.kode_prodi,
        "nama_prodi": sebelum_dto.nama_prodi,
        "jenjang": sebelum_dto.jenjang,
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
        "INSERT INTO mata_pelajaran (kode_mapel, nama_mapel, kelompok, aktif, is_contoh)
         VALUES ($1, $2, $3, $4, FALSE)
         RETURNING kode_mapel, nama_mapel, kelompok, aktif, is_contoh, dibuat_pada, diubah_pada",
    )
    .bind(&valid.kode_mapel)
    .bind(&valid.nama_mapel)
    .bind(valid.kelompok.as_deref())
    .bind(valid.aktif)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_mapel_dto(&row)?;
    let sesudah = serde_json::to_value(&valid).unwrap_or(Value::Null);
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
        "SELECT kode_mapel, nama_mapel, kelompok, aktif, is_contoh, dibuat_pada, diubah_pada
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
         SET nama_mapel = $1, kelompok = $2, aktif = $3, diubah_pada = now()
         WHERE kode_mapel = $4
         RETURNING kode_mapel, nama_mapel, kelompok, aktif, is_contoh, dibuat_pada, diubah_pada",
    )
    .bind(&valid.nama_mapel)
    .bind(valid.kelompok.as_deref())
    .bind(valid.aktif)
    .bind(&kode)
    .fetch_one(&mut *tx)
    .await?;

    let dto = row_to_mapel_dto(&row)?;
    let sebelum_val = json!({
        "kode_mapel": sebelum_dto.kode_mapel,
        "nama_mapel": sebelum_dto.nama_mapel,
        "kelompok": sebelum_dto.kelompok,
        "aktif": sebelum_dto.aktif,
    });
    let sesudah_val = json!({
        "kode_mapel": dto.kode_mapel,
        "nama_mapel": dto.nama_mapel,
        "kelompok": dto.kelompok,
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
    Ok(Json(dto))
}

pub async fn delete_mapel(
    HanyaAdmin(admin): HanyaAdmin,
    State(state): State<AppState>,
    Path(kode): Path<String>,
) -> Result<StatusCode, AppError> {
    let mut tx = state.pool.begin().await?;
    let before_row = sqlx::query(
        "SELECT kode_mapel, nama_mapel, kelompok, aktif, is_contoh, dibuat_pada, diubah_pada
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
    let mut kode_diimpor = Vec::with_capacity(parsed.valid.len());

    for (idx, item) in parsed.valid.iter().enumerate() {
        let nomor_baris = idx + 2;
        let res = sqlx::query(
            "INSERT INTO mata_pelajaran (kode_mapel, nama_mapel, kelompok, aktif, is_contoh)
             VALUES ($1, $2, $3, $4, FALSE)",
        )
        .bind(&item.kode_mapel)
        .bind(&item.nama_mapel)
        .bind(item.kelompok.as_deref())
        .bind(item.aktif)
        .execute(&mut *tx)
        .await;

        if let Err(err) = res {
            if let sqlx::Error::Database(db_err) = &err {
                if db_err.code().as_deref() == Some("23505") {
                    return Err(AppError::validation(
                        "Impor dibatalkan (seluruh baris di-rollback) karena ditemukan data duplikat di basis data.",
                        vec![format!(
                            "Baris {nomor_baris}: Kode '{}' atau nama '{}' sudah terdaftar.",
                            item.kode_mapel, item.nama_mapel
                        )],
                    ));
                }
            }
            return Err(AppError::from(err));
        }

        kode_diimpor.push(item.kode_mapel.clone());
    }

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
    let mut kode_diimpor = Vec::with_capacity(parsed.valid.len());

    for (idx, item) in parsed.valid.iter().enumerate() {
        let nomor_baris = idx + 2;
        let res = sqlx::query(
            "INSERT INTO program_studi (kode_prodi, nama_prodi, jenjang, fakultas, aktif, is_contoh)
             VALUES ($1, $2, $3, $4, $5, FALSE)",
        )
        .bind(&item.kode_prodi)
        .bind(&item.nama_prodi)
        .bind(&item.jenjang)
        .bind(&item.fakultas)
        .bind(item.aktif)
        .execute(&mut *tx)
        .await;

        if let Err(err) = res {
            if let sqlx::Error::Database(db_err) = &err {
                if db_err.code().as_deref() == Some("23505") {
                    return Err(AppError::validation(
                        "Impor dibatalkan (seluruh baris di-rollback) karena ditemukan kode program studi duplikat di basis data.",
                        vec![format!(
                            "Baris {nomor_baris}: Kode program studi '{}' sudah terdaftar.",
                            item.kode_prodi
                        )],
                    ));
                }
            }
            return Err(AppError::from(err));
        }

        kode_diimpor.push(item.kode_prodi.clone());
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
