use crate::audit::{catat_log_perubahan, hitung_perubahan, CatatLogParams};
use crate::auth::PenggunaTerautentikasi;
use crate::error::AppError;
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use shared::{
    format_jalur_sekolah, validasi_pemetaan, AksiLog, JenisSekolah, JurusanSma, KurikulumSma,
    PemetaanBatchRequest, PemetaanBatchResponse, PemetaanDto, PemetaanInput, StatusPemetaan,
    ToggleStatusRequest,
};
use std::collections::HashSet;
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

const PEMETAAN_LABEL_MAP: &[(&str, &str)] = &[
    ("program_studi_id", "Program Studi"),
    ("jenis_sekolah", "Jenis Sekolah"),
    ("kurikulum_sma", "Kurikulum SMA/MA"),
    ("jurusan_sma", "Jurusan SMA/MA"),
    ("jurusan_smk", "Jurusan SMK"),
    ("kode_mapel_1", "Mata Pelajaran 1"),
    ("kode_mapel_2", "Mata Pelajaran 2"),
    ("bobot_mapel_1", "Bobot Mapel 1 (%)"),
    ("bobot_mapel_2", "Bobot Mapel 2 (%)"),
    ("bobot_prestasi", "Bobot Prestasi (%)"),
    ("status", "Status"),
    ("catatan", "Catatan"),
];

#[derive(Debug, Deserialize)]
pub struct PemetaanFilterQuery {
    pub q: Option<String>,
    pub program_studi_id: Option<Uuid>,
    pub kode_mapel: Option<String>,
    pub jenis_sekolah: Option<String>,
    pub status: Option<String>,
}

fn row_to_pemetaan_dto(row: &sqlx::postgres::PgRow) -> Result<PemetaanDto, AppError> {
    let status_str: String = row.try_get("status")?;
    let status = StatusPemetaan::dari_str(&status_str)
        .ok_or_else(|| AppError::internal("Status pemetaan tidak valid."))?;
    let jenis_str: String = row.try_get("jenis_sekolah")?;
    let jenis_sekolah = JenisSekolah::dari_str(&jenis_str)
        .ok_or_else(|| AppError::internal("Jenis sekolah pemetaan tidak valid."))?;
    let kurikulum_opt: Option<String> = row.try_get("kurikulum_sma")?;
    let kurikulum_sma = kurikulum_opt
        .as_deref()
        .map(|s| {
            KurikulumSma::dari_str(s)
                .ok_or_else(|| AppError::internal("Kurikulum SMA pemetaan tidak valid."))
        })
        .transpose()?;
    let jurusan_opt: Option<String> = row.try_get("jurusan_sma")?;
    let jurusan_sma = jurusan_opt
        .as_deref()
        .map(|s| {
            JurusanSma::dari_str(s)
                .ok_or_else(|| AppError::internal("Jurusan SMA pemetaan tidak valid."))
        })
        .transpose()?;

    Ok(PemetaanDto {
        id: row.try_get("id")?,
        program_studi_id: row.try_get("program_studi_id")?,
        jenis_sekolah,
        kurikulum_sma,
        jurusan_sma,
        jurusan_smk: row.try_get("jurusan_smk")?,
        kode_prodi: row.try_get("kode_prodi")?,
        nama_prodi: row.try_get("nama_prodi")?,
        jenjang: row.try_get("jenjang")?,
        fakultas: row.try_get("fakultas")?,
        kode_mapel_1: row.try_get("kode_mapel_1")?,
        nama_mapel_1: row.try_get("nama_mapel_1")?,
        kode_mapel_2: row.try_get("kode_mapel_2")?,
        nama_mapel_2: row.try_get("nama_mapel_2")?,
        bobot_mapel_1: row.try_get("bobot_mapel_1")?,
        bobot_mapel_2: row.try_get("bobot_mapel_2")?,
        bobot_prestasi: row.try_get("bobot_prestasi")?,
        status,
        catatan: row.try_get("catatan")?,
        is_contoh: row.try_get("is_contoh")?,
        dibuat_oleh_nama: row.try_get("dibuat_oleh_nama")?,
        dibuat_oleh_nip: row.try_get("dibuat_oleh_nip")?,
        dibuat_pada: row.try_get("dibuat_pada")?,
        diubah_oleh_nama: row.try_get("diubah_oleh_nama")?,
        diubah_oleh_nip: row.try_get("diubah_oleh_nip")?,
        diubah_pada: row.try_get("diubah_pada")?,
    })
}

fn snapshot_pemetaan(dto: &PemetaanDto) -> Value {
    let mut b1 = dto.bobot_mapel_1;
    b1.rescale(2);
    let mut b2 = dto.bobot_mapel_2;
    b2.rescale(2);
    let mut bp = dto.bobot_prestasi;
    bp.rescale(2);
    json!({
        "program_studi_id": dto.program_studi_id.to_string(),
        "jenis_sekolah": dto.jenis_sekolah.as_str(),
        "kurikulum_sma": dto.kurikulum_sma.map(|k| k.as_str()),
        "jurusan_sma": dto.jurusan_sma.map(|j| j.as_str()),
        "jurusan_smk": dto.jurusan_smk,
        "kode_prodi": dto.kode_prodi,
        "nama_prodi": dto.nama_prodi,
        "kode_mapel_1": dto.kode_mapel_1,
        "kode_mapel_2": dto.kode_mapel_2,
        "bobot_mapel_1": b1.to_string(),
        "bobot_mapel_2": b2.to_string(),
        "bobot_prestasi": bp.to_string(),
        "status": dto.status.as_str(),
        "catatan": dto.catatan,
    })
}

const SELECT_PEMETAAN_BASE: &str = "
    SELECT
        pm.id,
        pm.program_studi_id,
        pm.jenis_sekolah,
        pm.kurikulum_sma,
        pm.jurusan_sma,
        pm.jurusan_smk,
        ps.kode_prodi,
        ps.nama_prodi,
        ps.jenjang,
        ps.fakultas,
        pm.kode_mapel_1,
        m1.nama_mapel AS nama_mapel_1,
        pm.kode_mapel_2,
        m2.nama_mapel AS nama_mapel_2,
        pm.bobot_mapel_1,
        pm.bobot_mapel_2,
        pm.bobot_prestasi,
        pm.status,
        pm.catatan,
        pm.is_contoh,
        u1.nama AS dibuat_oleh_nama,
        u1.nip AS dibuat_oleh_nip,
        pm.dibuat_pada,
        u2.nama AS diubah_oleh_nama,
        u2.nip AS diubah_oleh_nip,
        pm.diubah_pada
    FROM pemetaan_mapel pm
    JOIN program_studi ps ON ps.id = pm.program_studi_id
    JOIN mata_pelajaran m1 ON m1.kode_mapel = pm.kode_mapel_1
    LEFT JOIN mata_pelajaran m2 ON m2.kode_mapel = pm.kode_mapel_2
    JOIN pengguna u1 ON u1.id = pm.dibuat_oleh
    JOIN pengguna u2 ON u2.id = pm.diubah_oleh
";

async fn fetch_pemetaan_by_id_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<PemetaanDto>, AppError> {
    let sql = format!("{SELECT_PEMETAAN_BASE} WHERE pm.id = $1");
    let row = sqlx::query(&sql).bind(id).fetch_optional(&mut **tx).await?;
    row.as_ref().map(row_to_pemetaan_dto).transpose()
}

async fn pastikan_referensi_aktif(
    tx: &mut Transaction<'_, Postgres>,
    prodi_id: Uuid,
    kode_1: &str,
    kode_2: Option<&str>,
) -> Result<(String, String), AppError> {
    let prodi_aktif: Option<bool> =
        sqlx::query_scalar("SELECT aktif FROM program_studi WHERE id = $1")
            .bind(prodi_id)
            .fetch_optional(&mut **tx)
            .await?;
    match prodi_aktif {
        None => {
            return Err(AppError::validation(
                "Program studi tidak ditemukan.",
                vec!["Pilih program studi yang tersedia pada tabel referensi.".to_string()],
            ));
        }
        Some(false) => {
            return Err(AppError::validation(
                "Program studi berstatus nonaktif.",
                vec!["Aktifkan program studi terlebih dahulu atau pilih program studi aktif.".to_string()],
            ));
        }
        Some(true) => {}
    }

    let mapel_1_row = sqlx::query(
        "SELECT kode_mapel, aktif FROM mata_pelajaran WHERE LOWER(kode_mapel) = LOWER($1)",
    )
    .bind(kode_1)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(m1) = mapel_1_row else {
        return Err(AppError::validation(
            "Mata Pelajaran 1 tidak ditemukan pada tabel referensi.",
            vec![format!("Kode mata pelajaran \"{kode_1}\" tidak terdaftar di tabel referensi.")],
        ));
    };
    if !m1.try_get::<bool, _>("aktif")? {
        return Err(AppError::validation(
            "Mata Pelajaran 1 berstatus nonaktif.",
            vec![format!("Mata pelajaran \"{kode_1}\" sedang nonaktif.")],
        ));
    }
    let resolved_kode_1: String = m1.try_get("kode_mapel")?;

    let mut resolved_kode_2 = String::new();
    if let Some(k2) = kode_2 {
        let mapel_2_row = sqlx::query(
            "SELECT kode_mapel, aktif FROM mata_pelajaran WHERE LOWER(kode_mapel) = LOWER($1)",
        )
        .bind(k2)
        .fetch_optional(&mut **tx)
        .await?;
        let Some(m2) = mapel_2_row else {
            return Err(AppError::validation(
                "Mata Pelajaran 2 tidak ditemukan pada tabel referensi.",
                vec![format!("Kode mata pelajaran \"{k2}\" tidak terdaftar di tabel referensi.")],
            ));
        };
        if !m2.try_get::<bool, _>("aktif")? {
            return Err(AppError::validation(
                "Mata Pelajaran 2 berstatus nonaktif.",
                vec![format!("Mata pelajaran \"{k2}\" sedang nonaktif.")],
            ));
        }
        resolved_kode_2 = m2.try_get("kode_mapel")?;
        if resolved_kode_2.eq_ignore_ascii_case(&resolved_kode_1) {
            return Err(AppError::validation(
                "Mata pelajaran duplikat tidak diizinkan.",
                vec!["Mata Pelajaran 2 tidak boleh sama dengan Mata Pelajaran 1.".to_string()],
            ));
        }
    }

    Ok((resolved_kode_1, resolved_kode_2))
}

pub async fn list_pemetaan(
    PenggunaTerautentikasi(_user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Query(filter): Query<PemetaanFilterQuery>,
) -> Result<Json<Vec<PemetaanDto>>, AppError> {
    let q_like = filter
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let kode_mapel = filter
        .kode_mapel
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let jenis_sekolah = filter
        .jenis_sekolah
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("semua"))
        .map(|s| {
            JenisSekolah::dari_str(s)
                .map(|js| js.as_str().to_string())
                .ok_or_else(|| AppError::bad_request("Filter jenis sekolah harus 'SMA' (SMA/MA) atau 'SMK'."))
        })
        .transpose()?;

    let status = filter
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("semua"))
        .map(|s| {
            StatusPemetaan::dari_str(s)
                .map(|st| st.as_str().to_string())
                .ok_or_else(|| AppError::bad_request("Filter status harus 'aktif' atau 'nonaktif'."))
        })
        .transpose()?;

    let sql = format!(
        "{SELECT_PEMETAAN_BASE}
         WHERE ($1::text IS NULL OR (
                ps.nama_prodi ILIKE $1
             OR ps.kode_prodi ILIKE $1
             OR ps.fakultas ILIKE $1
             OR pm.jenis_sekolah ILIKE $1
             OR COALESCE(pm.kurikulum_sma, '') ILIKE $1
             OR COALESCE(pm.jurusan_sma, '') ILIKE $1
             OR COALESCE(pm.jurusan_smk, '') ILIKE $1
             OR m1.nama_mapel ILIKE $1
             OR m1.kode_mapel ILIKE $1
             OR COALESCE(m2.nama_mapel, '') ILIKE $1
             OR COALESCE(m2.kode_mapel, '') ILIKE $1
         ))
           AND ($2::uuid IS NULL OR pm.program_studi_id = $2)
           AND ($3::text IS NULL OR LOWER(pm.kode_mapel_1) = LOWER($3) OR LOWER(COALESCE(pm.kode_mapel_2, '')) = LOWER($3))
           AND ($4::text IS NULL OR pm.status = $4)
           AND ($5::text IS NULL OR pm.jenis_sekolah = $5)
         ORDER BY pm.diubah_pada DESC, ps.nama_prodi ASC"
    );

    let rows = sqlx::query(&sql)
        .bind(q_like)
        .bind(filter.program_studi_id)
        .bind(kode_mapel)
        .bind(status)
        .bind(jenis_sekolah)
        .fetch_all(&state.pool)
        .await?;

    let items = rows
        .iter()
        .map(row_to_pemetaan_dto)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Json(items))
}

pub async fn get_pemetaan(
    PenggunaTerautentikasi(_user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<PemetaanDto>, AppError> {
    let sql = format!("{SELECT_PEMETAAN_BASE} WHERE pm.id = $1");
    let row = sqlx::query(&sql).bind(id).fetch_optional(&state.pool).await?;
    let Some(row) = row else {
        return Err(AppError::not_found("Data pemetaan tidak ditemukan."));
    };
    Ok(Json(row_to_pemetaan_dto(&row)?))
}

pub async fn create_pemetaan(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Json(input): Json<PemetaanInput>,
) -> Result<(StatusCode, Json<PemetaanDto>), AppError> {
    let valid = validasi_pemetaan(&input)
        .map_err(|rincian| AppError::validation("Validasi pemetaan gagal.", rincian))?;

    let mut tx = state.pool.begin().await?;
    let (kode_1, kode_2_resolved) = pastikan_referensi_aktif(
        &mut tx,
        valid.program_studi_id,
        &valid.kode_mapel_1,
        valid.kode_mapel_2.as_deref(),
    )
    .await?;
    let kode_2_opt = if kode_2_resolved.is_empty() {
        None
    } else {
        Some(kode_2_resolved)
    };

    let kurikulum_str = valid.kurikulum_sma.map(|k| k.as_str());
    let jurusan_str = valid.jurusan_sma.map(|j| j.as_str());
    let jurusan_smk_str = valid.jurusan_smk.as_deref();

    let sudah_ada: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM pemetaan_mapel
            WHERE program_studi_id = $1
              AND jenis_sekolah = $2
              AND COALESCE(kurikulum_sma, '') = COALESCE($3, '')
              AND COALESCE(jurusan_sma, '') = COALESCE($4, '')
              AND COALESCE(jurusan_smk, '') = COALESCE($5, '')
        )",
    )
    .bind(valid.program_studi_id)
    .bind(valid.jenis_sekolah.as_str())
    .bind(kurikulum_str)
    .bind(jurusan_str)
    .bind(jurusan_smk_str)
    .fetch_one(&mut *tx)
    .await?;
    if sudah_ada {
        return Err(AppError::conflict(
            "Program studi dengan pilihan jenis sekolah dan jurusan ini sudah memiliki pemetaan. Silakan ubah pemetaan yang ada.",
        ));
    }

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO pemetaan_mapel
            (program_studi_id, jenis_sekolah, kurikulum_sma, jurusan_sma, jurusan_smk, kode_mapel_1, kode_mapel_2, bobot_mapel_1, bobot_mapel_2, bobot_prestasi, status, catatan, is_contoh, dibuat_oleh, diubah_oleh)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, FALSE, $13, $13)
         RETURNING id",
    )
    .bind(valid.program_studi_id)
    .bind(valid.jenis_sekolah.as_str())
    .bind(kurikulum_str)
    .bind(jurusan_str)
    .bind(jurusan_smk_str)
    .bind(&kode_1)
    .bind(kode_2_opt.as_deref())
    .bind(valid.bobot_mapel_1)
    .bind(if kode_2_opt.is_none() { Decimal::new(0, 2) } else { valid.bobot_mapel_2 })
    .bind(valid.bobot_prestasi)
    .bind(valid.status.as_str())
    .bind(valid.catatan.as_deref())
    .bind(user.id)
    .fetch_one(&mut *tx)
    .await?;

    let dto = fetch_pemetaan_by_id_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat pemetaan yang baru dibuat."))?;

    let sesudah = snapshot_pemetaan(&dto);
    let perubahan = hitung_perubahan(&json!({}), &sesudah, PEMETAAN_LABEL_MAP);
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "pemetaan_mapel",
            record_id: &id.to_string(),
            aksi: AksiLog::Tambah,
            pelaku: &user,
            data_sebelum: None,
            data_sesudah: Some(&sesudah),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

pub async fn update_pemetaan(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PemetaanInput>,
) -> Result<Json<PemetaanDto>, AppError> {
    let valid = validasi_pemetaan(&input)
        .map_err(|rincian| AppError::validation("Validasi pemetaan gagal.", rincian))?;

    let mut tx = state.pool.begin().await?;
    let Some(sebelum_dto) = fetch_pemetaan_by_id_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Data pemetaan tidak ditemukan."));
    };

    let (kode_1, kode_2_resolved) = pastikan_referensi_aktif(
        &mut tx,
        valid.program_studi_id,
        &valid.kode_mapel_1,
        valid.kode_mapel_2.as_deref(),
    )
    .await?;
    let kode_2_opt = if kode_2_resolved.is_empty() {
        None
    } else {
        Some(kode_2_resolved)
    };

    let kurikulum_str = valid.kurikulum_sma.map(|k| k.as_str());
    let jurusan_str = valid.jurusan_sma.map(|j| j.as_str());
    let jurusan_smk_str = valid.jurusan_smk.as_deref();

    let bentrok: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM pemetaan_mapel
            WHERE program_studi_id = $1
              AND jenis_sekolah = $2
              AND COALESCE(kurikulum_sma, '') = COALESCE($3, '')
              AND COALESCE(jurusan_sma, '') = COALESCE($4, '')
              AND COALESCE(jurusan_smk, '') = COALESCE($5, '')
              AND id <> $6
        )",
    )
    .bind(valid.program_studi_id)
    .bind(valid.jenis_sekolah.as_str())
    .bind(kurikulum_str)
    .bind(jurusan_str)
    .bind(jurusan_smk_str)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if bentrok {
        return Err(AppError::conflict(
            "Program studi dengan pilihan jenis sekolah dan jurusan ini sudah memiliki pemetaan. Silakan ubah pemetaan yang ada.",
        ));
    }

    sqlx::query(
        "UPDATE pemetaan_mapel
         SET program_studi_id = $1,
             jenis_sekolah = $2,
             kurikulum_sma = $3,
             jurusan_sma = $4,
             jurusan_smk = $5,
             kode_mapel_1 = $6,
             kode_mapel_2 = $7,
             bobot_mapel_1 = $8,
             bobot_mapel_2 = $9,
             bobot_prestasi = $10,
             status = $11,
             catatan = $12,
             diubah_oleh = $13,
             diubah_pada = now()
         WHERE id = $14",
    )
    .bind(valid.program_studi_id)
    .bind(valid.jenis_sekolah.as_str())
    .bind(kurikulum_str)
    .bind(jurusan_str)
    .bind(jurusan_smk_str)
    .bind(&kode_1)
    .bind(kode_2_opt.as_deref())
    .bind(valid.bobot_mapel_1)
    .bind(if kode_2_opt.is_none() { Decimal::new(0, 2) } else { valid.bobot_mapel_2 })
    .bind(valid.bobot_prestasi)
    .bind(valid.status.as_str())
    .bind(valid.catatan.as_deref())
    .bind(user.id)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    let sesudah_dto = fetch_pemetaan_by_id_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat pemetaan setelah pembaruan."))?;

    let sebelum_val = snapshot_pemetaan(&sebelum_dto);
    let sesudah_val = snapshot_pemetaan(&sesudah_dto);
    let perubahan = hitung_perubahan(&sebelum_val, &sesudah_val, PEMETAAN_LABEL_MAP);

    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "pemetaan_mapel",
            record_id: &id.to_string(),
            aksi: AksiLog::Ubah,
            pelaku: &user,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: Some(&sesudah_val),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    Ok(Json(sesudah_dto))
}

pub async fn toggle_status_pemetaan(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<ToggleStatusRequest>,
) -> Result<Json<PemetaanDto>, AppError> {
    let mut tx = state.pool.begin().await?;
    let Some(sebelum_dto) = fetch_pemetaan_by_id_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Data pemetaan tidak ditemukan."));
    };

    sqlx::query(
        "UPDATE pemetaan_mapel
         SET status = $1, diubah_oleh = $2, diubah_pada = now()
         WHERE id = $3",
    )
    .bind(req.status.as_str())
    .bind(user.id)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    let sesudah_dto = fetch_pemetaan_by_id_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat pemetaan setelah ubah status."))?;

    let sebelum_val = snapshot_pemetaan(&sebelum_dto);
    let sesudah_val = snapshot_pemetaan(&sesudah_dto);
    let perubahan = hitung_perubahan(&sebelum_val, &sesudah_val, PEMETAAN_LABEL_MAP);

    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "pemetaan_mapel",
            record_id: &id.to_string(),
            aksi: AksiLog::UbahStatus,
            pelaku: &user,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: Some(&sesudah_val),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    Ok(Json(sesudah_dto))
}

pub async fn delete_pemetaan(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut tx = state.pool.begin().await?;
    let Some(sebelum_dto) = fetch_pemetaan_by_id_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Data pemetaan tidak ditemukan."));
    };

    sqlx::query("DELETE FROM pemetaan_mapel WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let sebelum_val = snapshot_pemetaan(&sebelum_dto);
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "pemetaan_mapel",
            record_id: &id.to_string(),
            aksi: AksiLog::Hapus,
            pelaku: &user,
            data_sebelum: Some(&sebelum_val),
            data_sesudah: None,
            daftar_perubahan: &[],
        },
    )
    .await?;

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn upsert_pemetaan_batch(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Json(req): Json<PemetaanBatchRequest>,
) -> Result<Json<PemetaanBatchResponse>, AppError> {
    if req.daftar.is_empty() {
        return Err(AppError::validation(
            "Validasi pemetaan gagal.",
            vec!["Minimal satu jalur jenis sekolah dan jurusan wajib diisi sebelum menyimpan.".to_string()],
        ));
    }

    let mut errors = Vec::new();
    let mut validated_items = Vec::with_capacity(req.daftar.len());
    let mut seen_keys = HashSet::new();

    for item in &req.daftar {
        let label_jalur = format_jalur_sekolah(
            item.jenis_sekolah,
            item.kurikulum_sma,
            item.jurusan_sma,
            item.jurusan_smk.as_deref(),
        );
        if item.program_studi_id != req.program_studi_id {
            errors.push(format!(
                "[{label_jalur}] Program studi pada baris jalur tidak sesuai dengan program studi induk."
            ));
        }
        match validasi_pemetaan(item) {
            Ok(valid) => {
                let key = (
                    valid.jenis_sekolah.as_str().to_string(),
                    valid
                        .kurikulum_sma
                        .map(|k| k.as_str().to_string())
                        .unwrap_or_default(),
                    valid
                        .jurusan_sma
                        .map(|j| j.as_str().to_string())
                        .unwrap_or_default(),
                    valid.jurusan_smk.clone().unwrap_or_default(),
                );
                if !seen_keys.insert(key) {
                    errors.push(format!(
                        "[{label_jalur}] Jalur jenis sekolah dan jurusan duplikat dalam satu permintaan."
                    ));
                } else {
                    validated_items.push(valid);
                }
            }
            Err(rincian) => {
                for err in rincian {
                    errors.push(format!("[{label_jalur}] {err}"));
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(AppError::validation("Validasi pemetaan gagal.", errors));
    }

    let mut tx = state.pool.begin().await?;
    let mut jumlah_ditambah = 0usize;
    let mut jumlah_diperbarui = 0usize;
    let mut jumlah_tidak_berubah = 0usize;
    let mut hasil = Vec::with_capacity(validated_items.len());

    for valid in validated_items {
        let (kode_1, kode_2_resolved) = pastikan_referensi_aktif(
            &mut tx,
            valid.program_studi_id,
            &valid.kode_mapel_1,
            valid.kode_mapel_2.as_deref(),
        )
        .await?;
        let kode_2_opt = if kode_2_resolved.is_empty() {
            None
        } else {
            Some(kode_2_resolved)
        };
        let b2_val = if kode_2_opt.is_none() {
            Decimal::new(0, 2)
        } else {
            valid.bobot_mapel_2
        };

        let kurikulum_str = valid.kurikulum_sma.map(|k| k.as_str());
        let jurusan_str = valid.jurusan_sma.map(|j| j.as_str());
        let jurusan_smk_str = valid.jurusan_smk.as_deref();

        let existing_id: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM pemetaan_mapel
             WHERE program_studi_id = $1
               AND jenis_sekolah = $2
               AND COALESCE(kurikulum_sma, '') = COALESCE($3, '')
               AND COALESCE(jurusan_sma, '') = COALESCE($4, '')
               AND COALESCE(jurusan_smk, '') = COALESCE($5, '')",
        )
        .bind(valid.program_studi_id)
        .bind(valid.jenis_sekolah.as_str())
        .bind(kurikulum_str)
        .bind(jurusan_str)
        .bind(jurusan_smk_str)
        .fetch_optional(&mut *tx)
        .await?;

        match existing_id {
            None => {
                let id: Uuid = sqlx::query_scalar(
                    "INSERT INTO pemetaan_mapel
                        (program_studi_id, jenis_sekolah, kurikulum_sma, jurusan_sma, jurusan_smk, kode_mapel_1, kode_mapel_2, bobot_mapel_1, bobot_mapel_2, bobot_prestasi, status, catatan, is_contoh, dibuat_oleh, diubah_oleh)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, FALSE, $13, $13)
                     RETURNING id",
                )
                .bind(valid.program_studi_id)
                .bind(valid.jenis_sekolah.as_str())
                .bind(kurikulum_str)
                .bind(jurusan_str)
                .bind(jurusan_smk_str)
                .bind(&kode_1)
                .bind(kode_2_opt.as_deref())
                .bind(valid.bobot_mapel_1)
                .bind(b2_val)
                .bind(valid.bobot_prestasi)
                .bind(valid.status.as_str())
                .bind(valid.catatan.as_deref())
                .bind(user.id)
                .fetch_one(&mut *tx)
                .await?;

                let dto = fetch_pemetaan_by_id_tx(&mut tx, id)
                    .await?
                    .ok_or_else(|| AppError::internal("Gagal memuat pemetaan yang baru dibuat."))?;

                let sesudah = snapshot_pemetaan(&dto);
                let perubahan = hitung_perubahan(&json!({}), &sesudah, PEMETAAN_LABEL_MAP);
                catat_log_perubahan(
                    &mut tx,
                    CatatLogParams {
                        tabel_target: "pemetaan_mapel",
                        record_id: &id.to_string(),
                        aksi: AksiLog::Tambah,
                        pelaku: &user,
                        data_sebelum: None,
                        data_sesudah: Some(&sesudah),
                        daftar_perubahan: &perubahan,
                    },
                )
                .await?;

                jumlah_ditambah += 1;
                hasil.push(dto);
            }
            Some(id) => {
                let sebelum_dto = fetch_pemetaan_by_id_tx(&mut tx, id)
                    .await?
                    .ok_or_else(|| AppError::not_found("Data pemetaan tidak ditemukan."))?;

                let tidak_berubah = sebelum_dto.kode_mapel_1 == kode_1
                    && sebelum_dto.kode_mapel_2 == kode_2_opt
                    && sebelum_dto.bobot_mapel_1 == valid.bobot_mapel_1
                    && sebelum_dto.bobot_mapel_2 == b2_val
                    && sebelum_dto.bobot_prestasi == valid.bobot_prestasi
                    && sebelum_dto.status == valid.status
                    && sebelum_dto.catatan == valid.catatan;

                if tidak_berubah {
                    jumlah_tidak_berubah += 1;
                    hasil.push(sebelum_dto);
                    continue;
                }

                sqlx::query(
                    "UPDATE pemetaan_mapel
                     SET kode_mapel_1 = $1,
                         kode_mapel_2 = $2,
                         bobot_mapel_1 = $3,
                         bobot_mapel_2 = $4,
                         bobot_prestasi = $5,
                         status = $6,
                         catatan = $7,
                         diubah_oleh = $8,
                         diubah_pada = now()
                     WHERE id = $9",
                )
                .bind(&kode_1)
                .bind(kode_2_opt.as_deref())
                .bind(valid.bobot_mapel_1)
                .bind(b2_val)
                .bind(valid.bobot_prestasi)
                .bind(valid.status.as_str())
                .bind(valid.catatan.as_deref())
                .bind(user.id)
                .bind(id)
                .execute(&mut *tx)
                .await?;

                let sesudah_dto = fetch_pemetaan_by_id_tx(&mut tx, id)
                    .await?
                    .ok_or_else(|| AppError::internal("Gagal memuat pemetaan setelah pembaruan."))?;

                let sebelum_val = snapshot_pemetaan(&sebelum_dto);
                let sesudah_val = snapshot_pemetaan(&sesudah_dto);
                let perubahan = hitung_perubahan(&sebelum_val, &sesudah_val, PEMETAAN_LABEL_MAP);

                catat_log_perubahan(
                    &mut tx,
                    CatatLogParams {
                        tabel_target: "pemetaan_mapel",
                        record_id: &id.to_string(),
                        aksi: AksiLog::Ubah,
                        pelaku: &user,
                        data_sebelum: Some(&sebelum_val),
                        data_sesudah: Some(&sesudah_val),
                        daftar_perubahan: &perubahan,
                    },
                )
                .await?;

                jumlah_diperbarui += 1;
                hasil.push(sesudah_dto);
            }
        }
    }

    tx.commit().await?;
    Ok(Json(PemetaanBatchResponse {
        jumlah_ditambah,
        jumlah_diperbarui,
        jumlah_tidak_berubah,
        hasil,
    }))
}
