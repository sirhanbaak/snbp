use crate::audit::{
    catat_log_perubahan, catat_log_perubahan_batch, hitung_perubahan, CatatLogParams,
    LogPerubahanBatchItem,
};
use crate::auth::{HanyaAdmin, PenggunaTerautentikasi};
use crate::error::AppError;
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use shared::{
    format_jalur_sekolah, mapel_cocok_untuk_jalur, parse_csv_pemetaan, templat_csv_pemetaan,
    validasi_pemetaan, AksiLog,
    ImporReferensiRequest, ImporReferensiResponse, JenisSekolah, JurusanSma, KurikulumSma,
    PemetaanBatchRequest, PemetaanBatchResponse, PemetaanDto, PemetaanInput, PemetaanTervalidasi,
    PenggunaRingkas, Peran, PerubahanKolom, PredikatTka, StatusPemetaan, StatusTkaMapel,
    ToggleStatusRequest,
};
use sqlx::{Postgres, QueryBuilder, Row, Transaction};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

const MAX_BATCH_PEMETAAN: usize = 200;
const MAX_PEMETAAN_LIST_LIMIT: i64 = 2_000;
const MAX_SEARCH_QUERY_LEN: usize = 120;

const PEMETAAN_LABEL_MAP: &[(&str, &str)] = &[
    ("program_studi_id", "ID Program Studi"),
    ("kode_prodi", "Kode Program Studi"),
    ("jenis_sekolah", "Jenis Sekolah"),
    ("kurikulum_sma", "Kurikulum SMA/MA"),
    ("jurusan_sma", "Jurusan SMA/MA"),
    ("jurusan_smk_id", "ID Jurusan SMK"),
    ("jurusan_smk", "Jurusan SMK"),
    ("kode_mapel_1", "Mata Pelajaran 1"),
    ("kode_mapel_2", "Mata Pelajaran 2"),
    ("gunakan_validator_tka", "Validator TKA"),
    ("predikat_tka_mapel_1", "Prasyarat Predikat TKA Mapel 1"),
    ("predikat_tka_mapel_2", "Prasyarat Predikat TKA Mapel 2"),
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
    pub kode_prodi: Option<String>,
    pub kode_mapel: Option<String>,
    pub jenis_sekolah: Option<String>,
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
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
    let gunakan_validator_tka: bool = row.try_get("gunakan_validator_tka")?;
    let p1_str: String = row.try_get("predikat_tka_mapel_1")?;
    let predikat_tka_mapel_1 = PredikatTka::dari_str(&p1_str)
        .ok_or_else(|| AppError::internal("Prasyarat predikat TKA mapel 1 tidak valid."))?;
    let p2_str: String = row.try_get("predikat_tka_mapel_2")?;
    let predikat_tka_mapel_2 = PredikatTka::dari_str(&p2_str)
        .ok_or_else(|| AppError::internal("Prasyarat predikat TKA mapel 2 tidak valid."))?;

    Ok(PemetaanDto {
        id: row.try_get("id")?,
        program_studi_id: row.try_get("program_studi_id")?,
        jenis_sekolah,
        kurikulum_sma,
        jurusan_sma,
        jurusan_smk_id: row.try_get("jurusan_smk_id")?,
        jurusan_smk: row.try_get("jurusan_smk")?,
        kode_prodi: row.try_get("kode_prodi")?,
        nama_prodi: row.try_get("nama_prodi")?,
        jenjang: row.try_get("jenjang")?,
        fakultas: row.try_get("fakultas")?,
        kode_mapel_1: row.try_get("kode_mapel_1")?,
        nama_mapel_1: row.try_get("nama_mapel_1")?,
        kode_mapel_2: row.try_get("kode_mapel_2")?,
        nama_mapel_2: row.try_get("nama_mapel_2")?,
        gunakan_validator_tka,
        predikat_tka_mapel_1,
        predikat_tka_mapel_2,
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
        "jurusan_smk_id": dto.jurusan_smk_id,
        "jurusan_smk": dto.jurusan_smk,
        "kode_prodi": dto.kode_prodi,
        "nama_prodi": dto.nama_prodi,
        "kode_mapel_1": dto.kode_mapel_1,
        "kode_mapel_2": dto.kode_mapel_2,
        "gunakan_validator_tka": dto.gunakan_validator_tka,
        "predikat_tka_mapel_1": dto.predikat_tka_mapel_1.as_str(),
        "predikat_tka_mapel_2": dto.predikat_tka_mapel_2.as_str(),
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
        pm.jurusan_smk_id,
        COALESCE(js.nama_jurusan, pm.jurusan_smk) AS jurusan_smk,
        pm.kode_prodi,
        ps.nama_prodi,
        ps.jenjang,
        ps.fakultas_id AS prodi_fakultas_id,
        COALESCE(f.nama_fakultas, ps.fakultas) AS fakultas,
        pm.kode_mapel_1,
        m1.nama_mapel AS nama_mapel_1,
        pm.kode_mapel_2,
        m2.nama_mapel AS nama_mapel_2,
        pm.gunakan_validator_tka,
        pm.predikat_tka_mapel_1,
        pm.predikat_tka_mapel_2,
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
    JOIN program_studi ps ON ps.kode_prodi = pm.kode_prodi
    LEFT JOIN fakultas f ON f.fakultas_id = ps.fakultas_id
    LEFT JOIN jurusan_smk js ON js.jurusan_smk_id = pm.jurusan_smk_id
    JOIN mata_pelajaran m1 ON m1.kode_mapel = pm.kode_mapel_1
    LEFT JOIN mata_pelajaran m2 ON m2.kode_mapel = pm.kode_mapel_2
    JOIN pengguna u1 ON u1.id = pm.dibuat_oleh
    JOIN pengguna u2 ON u2.id = pm.diubah_oleh
";

fn pastikan_wenang_fakultas(
    user: &PenggunaRingkas,
    prodi_fakultas_id: Option<i32>,
) -> Result<(), AppError> {
    if user.peran == Peran::Administrator {
        return Ok(());
    }
    let Some(user_fid) = user.fakultas_id else {
        return Err(AppError::forbidden(
            "Akses ditolak. Akun Anda belum terhubung ke fakultas; hubungi Administrator.",
        ));
    };
    if prodi_fakultas_id != Some(user_fid) {
        return Err(AppError::forbidden(
            "Akses ditolak. Anda hanya berwenang mengelola program studi pada fakultas Anda.",
        ));
    }
    Ok(())
}

fn pesan_mapel_tidak_sesuai(
    jenis: JenisSekolah,
    jurusan: Option<JurusanSma>,
    nomor: u8,
    kode: &str,
) -> String {
    match jenis {
        JenisSekolah::Smk => format!(
            "Mata Pelajaran {nomor} ({kode}) tidak sesuai untuk jalur SMK (kelompok mapel AGAMA tidak dapat dipilih)."
        ),
        JenisSekolah::Sma => match jurusan {
            Some(j) => {
                let label = j.label_id();
                format!(
                    "Mata Pelajaran {nomor} ({kode}) tidak sesuai dengan kelompok jurusan {label} (hanya UMUM dan {label})."
                )
            }
            None => format!("Mata Pelajaran {nomor} ({kode}) tidak sesuai dengan jalur SMA/MA."),
        },
    }
}

fn validasi_kesesuaian_kelompok_mapel(
    jenis: JenisSekolah,
    kurikulum: Option<KurikulumSma>,
    jurusan: Option<JurusanSma>,
    kode_1: &str,
    kelompok_1: Option<&str>,
    kode_2: Option<&str>,
    kelompok_2: Option<&str>,
) -> Result<(), AppError> {
    let mut errs = Vec::new();
    if !mapel_cocok_untuk_jalur(Some(jenis), kurikulum, jurusan, kelompok_1) {
        errs.push(pesan_mapel_tidak_sesuai(jenis, jurusan, 1, kode_1));
    }
    if let Some(k2) = kode_2 {
        if !mapel_cocok_untuk_jalur(Some(jenis), kurikulum, jurusan, kelompok_2) {
            errs.push(pesan_mapel_tidak_sesuai(jenis, jurusan, 2, k2));
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(AppError::validation(
            "Mata pelajaran tidak sesuai dengan jalur sekolah atau jurusan.",
            errs,
        ))
    }
}

async fn resolve_jurusan_smk_aktif_tx(
    tx: &mut Transaction<'_, Postgres>,
    jurusan_smk_id: Option<i32>,
    jurusan_smk: Option<&str>,
) -> Result<(i32, String), AppError> {
    let row = if let Some(jid) = jurusan_smk_id {
        sqlx::query(
            "SELECT jurusan_smk_id, nama_jurusan, aktif FROM jurusan_smk WHERE jurusan_smk_id = $1",
        )
        .bind(jid)
        .fetch_optional(&mut **tx)
        .await?
    } else if let Some(nama) = jurusan_smk.map(str::trim).filter(|s| !s.is_empty()) {
        sqlx::query(
            "SELECT jurusan_smk_id, nama_jurusan, aktif FROM jurusan_smk WHERE LOWER(TRIM(nama_jurusan)) = LOWER($1)",
        )
        .bind(nama)
        .fetch_optional(&mut **tx)
        .await?
    } else {
        None
    };

    let Some(row) = row else {
        return Err(AppError::validation(
            "Jurusan SMK tidak ditemukan pada tabel referensi.",
            vec!["Jurusan SMK yang dipilih tidak terdaftar di tabel referensi jurusan SMK.".to_string()],
        ));
    };

    let id: i32 = row.try_get("jurusan_smk_id")?;
    let nama: String = row.try_get("nama_jurusan")?;
    let aktif: bool = row.try_get("aktif")?;
    if !aktif {
        return Err(AppError::validation(
            "Jurusan SMK berstatus nonaktif.",
            vec![format!("Jurusan SMK \"{nama}\" sedang berstatus nonaktif.")],
        ));
    }
    Ok((id, nama))
}

async fn fetch_pemetaan_by_id_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<PemetaanDto>, AppError> {
    let sql = format!("{SELECT_PEMETAAN_BASE} WHERE pm.id = $1");
    let row = sqlx::query(&sql).bind(id).fetch_optional(&mut **tx).await?;
    row.as_ref().map(row_to_pemetaan_dto).transpose()
}

async fn fetch_pemetaan_with_fakultas_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<(PemetaanDto, Option<i32>)>, AppError> {
    let sql = format!("{SELECT_PEMETAAN_BASE} WHERE pm.id = $1");
    let row = sqlx::query(&sql).bind(id).fetch_optional(&mut **tx).await?;
    match row {
        None => Ok(None),
        Some(r) => {
            let dto = row_to_pemetaan_dto(&r)?;
            let fak_id: Option<i32> = r.try_get("prodi_fakultas_id")?;
            Ok(Some((dto, fak_id)))
        }
    }
}

async fn resolve_prodi_aktif_tx(
    tx: &mut Transaction<'_, Postgres>,
    kode_prodi: &str,
    program_studi_id: Option<Uuid>,
) -> Result<(Uuid, String, Option<i32>), AppError> {
    let trimmed_kode = kode_prodi.trim();
    let row = if !trimmed_kode.is_empty() {
        sqlx::query(
            "SELECT id, kode_prodi, fakultas_id, aktif FROM program_studi WHERE LOWER(kode_prodi) = LOWER($1)",
        )
        .bind(trimmed_kode)
        .fetch_optional(&mut **tx)
        .await?
    } else if let Some(pid) = program_studi_id {
        sqlx::query("SELECT id, kode_prodi, fakultas_id, aktif FROM program_studi WHERE id = $1")
            .bind(pid)
            .fetch_optional(&mut **tx)
            .await?
    } else {
        None
    };

    let Some(row) = row else {
        return Err(AppError::validation(
            "Program studi tidak ditemukan.",
            vec!["Pilih program studi yang tersedia pada tabel referensi.".to_string()],
        ));
    };

    let aktif: bool = row.try_get("aktif")?;
    if !aktif {
        return Err(AppError::validation(
            "Program studi berstatus nonaktif.",
            vec!["Aktifkan program studi terlebih dahulu atau pilih program studi aktif.".to_string()],
        ));
    }

    let id: Uuid = row.try_get("id")?;
    let kode: String = row.try_get("kode_prodi")?;
    let fak_id: Option<i32> = row.try_get("fakultas_id")?;
    Ok((id, kode, fak_id))
}

struct ReferensiPemetaanTerverifikasi {
    prodi_id: Uuid,
    kode_prodi: String,
    fakultas_id: Option<i32>,
    kode_1: String,
    kelompok_1: Option<String>,
    status_tka_1: StatusTkaMapel,
    kode_2: Option<String>,
    kelompok_2: Option<String>,
    status_tka_2: Option<StatusTkaMapel>,
}

async fn pastikan_referensi_aktif(
    tx: &mut Transaction<'_, Postgres>,
    kode_prodi: &str,
    prodi_id: Option<Uuid>,
    kode_1: &str,
    kode_2: Option<&str>,
) -> Result<ReferensiPemetaanTerverifikasi, AppError> {
    let (resolved_prodi_id, resolved_kode_prodi, resolved_fakultas_id) =
        resolve_prodi_aktif_tx(tx, kode_prodi, prodi_id).await?;

    let mapel_1_row = sqlx::query(
        "SELECT kode_mapel, kelompok, aktif, status_tka FROM mata_pelajaran WHERE LOWER(kode_mapel) = LOWER($1)",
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
    let kelompok_1: Option<String> = m1.try_get("kelompok")?;
    let status_tka_1_str: String = m1.try_get("status_tka")?;
    let status_tka_1 = StatusTkaMapel::dari_str(&status_tka_1_str).unwrap_or_default();

    let mut resolved_kode_2 = None;
    let mut kelompok_2 = None;
    let mut status_tka_2 = None;
    if let Some(k2) = kode_2 {
        let mapel_2_row = sqlx::query(
            "SELECT kode_mapel, kelompok, aktif, status_tka FROM mata_pelajaran WHERE LOWER(kode_mapel) = LOWER($1)",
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
        let k2_res: String = m2.try_get("kode_mapel")?;
        if k2_res.eq_ignore_ascii_case(&resolved_kode_1) {
            return Err(AppError::validation(
                "Mata pelajaran duplikat tidak diizinkan.",
                vec!["Mata Pelajaran 2 tidak boleh sama dengan Mata Pelajaran 1.".to_string()],
            ));
        }
        kelompok_2 = m2.try_get("kelompok")?;
        let s2_str: String = m2.try_get("status_tka")?;
        status_tka_2 = Some(StatusTkaMapel::dari_str(&s2_str).unwrap_or_default());
        resolved_kode_2 = Some(k2_res);
    }

    Ok(ReferensiPemetaanTerverifikasi {
        prodi_id: resolved_prodi_id,
        kode_prodi: resolved_kode_prodi,
        fakultas_id: resolved_fakultas_id,
        kode_1: resolved_kode_1,
        kelompok_1,
        status_tka_1,
        kode_2: resolved_kode_2,
        kelompok_2,
        status_tka_2,
    })
}

pub async fn list_pemetaan(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Query(filter): Query<PemetaanFilterQuery>,
) -> Result<Json<Vec<PemetaanDto>>, AppError> {
    if user.peran != Peran::Administrator && user.fakultas_id.is_none() {
        return Ok(Json(Vec::new()));
    }
    let batas_fakultas = if user.peran == Peran::Administrator {
        None
    } else {
        user.fakultas_id
    };
    if let Some(q_raw) = filter.q.as_deref().map(str::trim) {
        if q_raw.chars().count() > MAX_SEARCH_QUERY_LEN {
            return Err(AppError::bad_request(
                "Kata kunci pencarian maksimal 120 karakter.",
            ));
        }
    }
    let q_like = filter
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", shared::escape_like_pattern(s)));

    let kode_prodi = filter
        .kode_prodi
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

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

    let limit = filter
        .limit
        .unwrap_or(MAX_PEMETAAN_LIST_LIMIT)
        .clamp(1, MAX_PEMETAAN_LIST_LIMIT);
    let offset = filter.offset.unwrap_or(0).max(0);

    let sql = format!(
        "{SELECT_PEMETAAN_BASE}
         WHERE ($1::text IS NULL OR (
                ps.nama_prodi ILIKE $1 ESCAPE '\\'
             OR pm.kode_prodi ILIKE $1 ESCAPE '\\'
             OR ps.fakultas ILIKE $1 ESCAPE '\\'
             OR pm.jenis_sekolah ILIKE $1 ESCAPE '\\'
             OR COALESCE(pm.kurikulum_sma, '') ILIKE $1 ESCAPE '\\'
             OR COALESCE(pm.jurusan_sma, '') ILIKE $1 ESCAPE '\\'
             OR COALESCE(js.nama_jurusan, pm.jurusan_smk, '') ILIKE $1 ESCAPE '\\'
             OR m1.nama_mapel ILIKE $1 ESCAPE '\\'
             OR m1.kode_mapel ILIKE $1 ESCAPE '\\'
             OR COALESCE(m2.nama_mapel, '') ILIKE $1 ESCAPE '\\'
             OR COALESCE(m2.kode_mapel, '') ILIKE $1 ESCAPE '\\'
         ))
           AND ($2::uuid IS NULL OR pm.program_studi_id = $2)
           AND ($3::text IS NULL OR LOWER(pm.kode_mapel_1) = LOWER($3) OR LOWER(COALESCE(pm.kode_mapel_2, '')) = LOWER($3))
           AND ($4::text IS NULL OR pm.status = $4)
           AND ($5::text IS NULL OR pm.jenis_sekolah = $5)
           AND ($6::text IS NULL OR LOWER(pm.kode_prodi) = LOWER($6))
           AND ($7::integer IS NULL OR ps.fakultas_id = $7)
         ORDER BY pm.diubah_pada DESC, ps.nama_prodi ASC
         LIMIT $8 OFFSET $9"
    );

    let rows = crate::db::retry_read_once("list_pemetaan", || async {
        sqlx::query(&sql)
            .bind(q_like.as_deref())
            .bind(filter.program_studi_id)
            .bind(kode_mapel.as_deref())
            .bind(status.as_deref())
            .bind(jenis_sekolah.as_deref())
            .bind(kode_prodi.as_deref())
            .bind(batas_fakultas)
            .bind(limit)
            .bind(offset)
            .fetch_all(&state.pool)
            .await
    })
    .await?;

    let items = rows
        .iter()
        .map(row_to_pemetaan_dto)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Json(items))
}

pub async fn get_pemetaan(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<PemetaanDto>, AppError> {
    let sql = format!("{SELECT_PEMETAAN_BASE} WHERE pm.id = $1");
    let row = crate::db::retry_read_once("get_pemetaan", || async {
        sqlx::query(&sql).bind(id).fetch_optional(&state.pool).await
    })
    .await?;
    let Some(row) = row else {
        return Err(AppError::not_found("Data pemetaan tidak ditemukan."));
    };
    let fak_id: Option<i32> = row.try_get("prodi_fakultas_id")?;
    pastikan_wenang_fakultas(&user, fak_id)?;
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
    let ref_data = pastikan_referensi_aktif(
        &mut tx,
        &valid.kode_prodi,
        valid.program_studi_id,
        &valid.kode_mapel_1,
        valid.kode_mapel_2.as_deref(),
    )
    .await?;
    pastikan_wenang_fakultas(&user, ref_data.fakultas_id)?;
    let prodi_id = ref_data.prodi_id;
    let resolved_kode_prodi = ref_data.kode_prodi;
    let kode_1 = ref_data.kode_1;
    let kode_2_opt = ref_data.kode_2;
    validasi_kesesuaian_kelompok_mapel(
        valid.jenis_sekolah,
        valid.kurikulum_sma,
        valid.jurusan_sma,
        &kode_1,
        ref_data.kelompok_1.as_deref(),
        kode_2_opt.as_deref(),
        ref_data.kelompok_2.as_deref(),
    )?;

    let kurikulum_str = valid.kurikulum_sma.map(|k| k.as_str());
    let jurusan_str = valid.jurusan_sma.map(|j| j.as_str());
    let (resolved_smk_id, resolved_smk_nama) = if valid.jenis_sekolah == JenisSekolah::Smk {
        let (sid, snama) = resolve_jurusan_smk_aktif_tx(
            &mut tx,
            valid.jurusan_smk_id,
            valid.jurusan_smk.as_deref(),
        )
        .await?;
        (Some(sid), Some(snama))
    } else {
        (None, None)
    };

    let sudah_ada: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM pemetaan_mapel
            WHERE kode_prodi = $1
              AND jenis_sekolah = $2
              AND COALESCE(kurikulum_sma, '') = COALESCE($3, '')
              AND COALESCE(jurusan_sma, '') = COALESCE($4, '')
              AND COALESCE(jurusan_smk_id, 0) = COALESCE($5, 0)
        )",
    )
    .bind(&resolved_kode_prodi)
    .bind(valid.jenis_sekolah.as_str())
    .bind(kurikulum_str)
    .bind(jurusan_str)
    .bind(resolved_smk_id)
    .fetch_one(&mut *tx)
    .await?;
    if sudah_ada {
        return Err(AppError::conflict(
            "Program studi dengan pilihan jenis sekolah dan jurusan ini sudah memiliki pemetaan. Silakan ubah pemetaan yang ada.",
        ));
    }

    let tka_p1 = if valid.gunakan_validator_tka && ref_data.status_tka_1.adalah_mapel_tka() {
        valid.predikat_tka_mapel_1
    } else {
        PredikatTka::NonPrasyarat
    };
    let tka_p2 = if valid.gunakan_validator_tka
        && kode_2_opt.is_some()
        && ref_data.status_tka_2.is_some_and(|s| s.adalah_mapel_tka())
    {
        valid.predikat_tka_mapel_2
    } else {
        PredikatTka::NonPrasyarat
    };

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO pemetaan_mapel
            (program_studi_id, kode_prodi, jenis_sekolah, kurikulum_sma, jurusan_sma, jurusan_smk_id, jurusan_smk, kode_mapel_1, kode_mapel_2, bobot_mapel_1, bobot_mapel_2, bobot_prestasi, status, catatan, is_contoh, dibuat_oleh, diubah_oleh, gunakan_validator_tka, predikat_tka_mapel_1, predikat_tka_mapel_2)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, FALSE, $15, $15, $16, $17, $18)
         RETURNING id",
    )
    .bind(prodi_id)
    .bind(&resolved_kode_prodi)
    .bind(valid.jenis_sekolah.as_str())
    .bind(kurikulum_str)
    .bind(jurusan_str)
    .bind(resolved_smk_id)
    .bind(resolved_smk_nama.as_deref())
    .bind(&kode_1)
    .bind(kode_2_opt.as_deref())
    .bind(valid.bobot_mapel_1)
    .bind(if kode_2_opt.is_none() { Decimal::new(0, 2) } else { valid.bobot_mapel_2 })
    .bind(valid.bobot_prestasi)
    .bind(valid.status.as_str())
    .bind(valid.catatan.as_deref())
    .bind(user.id)
    .bind(valid.gunakan_validator_tka)
    .bind(tka_p1.as_str())
    .bind(tka_p2.as_str())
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
    let Some((sebelum_dto, sebelum_fakultas_id)) = fetch_pemetaan_with_fakultas_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Data pemetaan tidak ditemukan."));
    };
    pastikan_wenang_fakultas(&user, sebelum_fakultas_id)?;

    let ref_data = pastikan_referensi_aktif(
        &mut tx,
        &valid.kode_prodi,
        valid.program_studi_id,
        &valid.kode_mapel_1,
        valid.kode_mapel_2.as_deref(),
    )
    .await?;
    pastikan_wenang_fakultas(&user, ref_data.fakultas_id)?;
    let prodi_id = ref_data.prodi_id;
    let resolved_kode_prodi = ref_data.kode_prodi;
    let kode_1 = ref_data.kode_1;
    let kode_2_opt = ref_data.kode_2;
    validasi_kesesuaian_kelompok_mapel(
        valid.jenis_sekolah,
        valid.kurikulum_sma,
        valid.jurusan_sma,
        &kode_1,
        ref_data.kelompok_1.as_deref(),
        kode_2_opt.as_deref(),
        ref_data.kelompok_2.as_deref(),
    )?;

    let kurikulum_str = valid.kurikulum_sma.map(|k| k.as_str());
    let jurusan_str = valid.jurusan_sma.map(|j| j.as_str());
    let (resolved_smk_id, resolved_smk_nama) = if valid.jenis_sekolah == JenisSekolah::Smk {
        let (sid, snama) = resolve_jurusan_smk_aktif_tx(
            &mut tx,
            valid.jurusan_smk_id,
            valid.jurusan_smk.as_deref(),
        )
        .await?;
        (Some(sid), Some(snama))
    } else {
        (None, None)
    };

    let bentrok: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM pemetaan_mapel
            WHERE kode_prodi = $1
              AND jenis_sekolah = $2
              AND COALESCE(kurikulum_sma, '') = COALESCE($3, '')
              AND COALESCE(jurusan_sma, '') = COALESCE($4, '')
              AND COALESCE(jurusan_smk_id, 0) = COALESCE($5, 0)
              AND id <> $6
        )",
    )
    .bind(&resolved_kode_prodi)
    .bind(valid.jenis_sekolah.as_str())
    .bind(kurikulum_str)
    .bind(jurusan_str)
    .bind(resolved_smk_id)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if bentrok {
        return Err(AppError::conflict(
            "Program studi dengan pilihan jenis sekolah dan jurusan ini sudah memiliki pemetaan. Silakan ubah pemetaan yang ada.",
        ));
    }

    let tka_p1 = if valid.gunakan_validator_tka && ref_data.status_tka_1.adalah_mapel_tka() {
        valid.predikat_tka_mapel_1
    } else {
        PredikatTka::NonPrasyarat
    };
    let tka_p2 = if valid.gunakan_validator_tka
        && kode_2_opt.is_some()
        && ref_data.status_tka_2.is_some_and(|s| s.adalah_mapel_tka())
    {
        valid.predikat_tka_mapel_2
    } else {
        PredikatTka::NonPrasyarat
    };

    sqlx::query(
        "UPDATE pemetaan_mapel
         SET program_studi_id = $1,
             kode_prodi = $2,
             jenis_sekolah = $3,
             kurikulum_sma = $4,
             jurusan_sma = $5,
             jurusan_smk_id = $6,
             jurusan_smk = $7,
             kode_mapel_1 = $8,
             kode_mapel_2 = $9,
             bobot_mapel_1 = $10,
             bobot_mapel_2 = $11,
             bobot_prestasi = $12,
             status = $13,
             catatan = $14,
             gunakan_validator_tka = $15,
             predikat_tka_mapel_1 = $16,
             predikat_tka_mapel_2 = $17,
             diubah_oleh = $18,
             diubah_pada = now()
         WHERE id = $19",
    )
    .bind(prodi_id)
    .bind(&resolved_kode_prodi)
    .bind(valid.jenis_sekolah.as_str())
    .bind(kurikulum_str)
    .bind(jurusan_str)
    .bind(resolved_smk_id)
    .bind(resolved_smk_nama.as_deref())
    .bind(&kode_1)
    .bind(kode_2_opt.as_deref())
    .bind(valid.bobot_mapel_1)
    .bind(if kode_2_opt.is_none() { Decimal::new(0, 2) } else { valid.bobot_mapel_2 })
    .bind(valid.bobot_prestasi)
    .bind(valid.status.as_str())
    .bind(valid.catatan.as_deref())
    .bind(valid.gunakan_validator_tka)
    .bind(tka_p1.as_str())
    .bind(tka_p2.as_str())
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
    let Some((sebelum_dto, prodi_fakultas_id)) = fetch_pemetaan_with_fakultas_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Data pemetaan tidak ditemukan."));
    };
    pastikan_wenang_fakultas(&user, prodi_fakultas_id)?;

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
    let Some((sebelum_dto, prodi_fakultas_id)) = fetch_pemetaan_with_fakultas_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Data pemetaan tidak ditemukan."));
    };
    pastikan_wenang_fakultas(&user, prodi_fakultas_id)?;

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
    if req.daftar.len() > MAX_BATCH_PEMETAAN {
        return Err(AppError::validation(
            "Validasi pemetaan gagal.",
            vec![format!(
                "Jumlah jalur dalam satu batch melebihi batas maksimal ({MAX_BATCH_PEMETAAN} jalur)."
            )],
        ));
    }

    let mut errors = Vec::new();
    let mut validated_items = Vec::with_capacity(req.daftar.len());
    let mut seen_keys = HashSet::new();

    let req_kode_prodi = req.kode_prodi.trim().to_string();
    for item in &req.daftar {
        let label_jalur = format_jalur_sekolah(
            item.jenis_sekolah,
            item.kurikulum_sma,
            item.jurusan_sma,
            item.jurusan_smk.as_deref(),
        );
        let item_kode = item.kode_prodi.trim();
        let prodi_cocok = if !req_kode_prodi.is_empty() {
            item_kode.eq_ignore_ascii_case(&req_kode_prodi)
                || (item_kode.is_empty() && item.program_studi_id == req.program_studi_id)
        } else {
            item.program_studi_id == req.program_studi_id
        };
        if !prodi_cocok {
            errors.push(format!(
                "[{label_jalur}] Program studi pada baris jalur tidak sesuai dengan program studi induk."
            ));
        }
        match validasi_pemetaan(item) {
            Ok(valid) => {
                let smk_key = valid
                    .jurusan_smk_id
                    .map(|id| format!("id:{id}"))
                    .unwrap_or_else(|| {
                        valid
                            .jurusan_smk
                            .as_deref()
                            .map(|s| format!("nm:{}", s.trim().to_ascii_lowercase()))
                            .unwrap_or_default()
                    });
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
                    smk_key,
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

    // 1. Validasi & resolusi Program Studi berdasarkan kode_prodi (atau fallback program_studi_id)
    let (resolved_prodi_id, resolved_kode_prodi, target_fakultas_id) =
        resolve_prodi_aktif_tx(&mut tx, &req_kode_prodi, req.program_studi_id).await?;
    pastikan_wenang_fakultas(&user, target_fakultas_id)?;

    // 1b. Muat tabel referensi jurusan SMK dalam 1 kueri jika batch memuat jalur SMK
    struct SmkMeta {
        id: i32,
        nama: String,
        aktif: bool,
    }
    let mut smk_by_id: HashMap<i32, SmkMeta> = HashMap::new();
    let mut smk_by_name: HashMap<String, SmkMeta> = HashMap::new();
    if validated_items
        .iter()
        .any(|v| v.jenis_sekolah == JenisSekolah::Smk)
    {
        let smk_rows = sqlx::query("SELECT jurusan_smk_id, nama_jurusan, aktif FROM jurusan_smk")
            .fetch_all(&mut *tx)
            .await?;
        for r in smk_rows {
            let id: i32 = r.try_get("jurusan_smk_id")?;
            let nama: String = r.try_get("nama_jurusan")?;
            let aktif: bool = r.try_get("aktif")?;
            smk_by_id.insert(
                id,
                SmkMeta {
                    id,
                    nama: nama.clone(),
                    aktif,
                },
            );
            smk_by_name.insert(
                nama.trim().to_ascii_lowercase(),
                SmkMeta { id, nama, aktif },
            );
        }
    }

    let mut resolved_smk_aktif: Vec<bool> = Vec::with_capacity(validated_items.len());
    let mut seen_resolved_keys: HashSet<(String, String, String, i32)> =
        HashSet::with_capacity(validated_items.len());
    for valid in &mut validated_items {
        if valid.jenis_sekolah == JenisSekolah::Smk {
            let meta = if let Some(jid) = valid.jurusan_smk_id {
                smk_by_id.get(&jid)
            } else if let Some(ref nama) = valid.jurusan_smk {
                smk_by_name.get(&nama.trim().to_ascii_lowercase())
            } else {
                None
            };
            let Some(meta) = meta else {
                return Err(AppError::validation(
                    "Jurusan SMK tidak ditemukan pada tabel referensi.",
                    vec!["Jurusan SMK yang dipilih tidak terdaftar di tabel referensi jurusan SMK.".to_string()],
                ));
            };
            valid.jurusan_smk_id = Some(meta.id);
            valid.jurusan_smk = Some(meta.nama.clone());
            resolved_smk_aktif.push(meta.aktif);
        } else {
            resolved_smk_aktif.push(true);
        }
        let res_key = (
            valid.jenis_sekolah.as_str().to_string(),
            valid
                .kurikulum_sma
                .map(|k| k.as_str().to_string())
                .unwrap_or_default(),
            valid
                .jurusan_sma
                .map(|j| j.as_str().to_string())
                .unwrap_or_default(),
            valid.jurusan_smk_id.unwrap_or(0),
        );
        if !seen_resolved_keys.insert(res_key) {
            let label_jalur = format_jalur_sekolah(
                valid.jenis_sekolah,
                valid.kurikulum_sma,
                valid.jurusan_sma,
                valid.jurusan_smk.as_deref(),
            );
            return Err(AppError::validation(
                "Validasi pemetaan gagal.",
                vec![format!(
                    "[{label_jalur}] Jalur jenis sekolah dan jurusan duplikat dalam satu permintaan."
                )],
            ));
        }
    }

    // 2. Ambil seluruh kode mata pelajaran unik dalam 1 kueri
    let mut kode_unik_lower: Vec<String> = Vec::new();
    let mut kode_seen = HashSet::new();
    for valid in &validated_items {
        let k1 = valid.kode_mapel_1.to_ascii_lowercase();
        if kode_seen.insert(k1.clone()) {
            kode_unik_lower.push(k1);
        }
        if let Some(k2) = valid.kode_mapel_2.as_deref() {
            let k2_low = k2.to_ascii_lowercase();
            if kode_seen.insert(k2_low.clone()) {
                kode_unik_lower.push(k2_low);
            }
        }
    }

    let mapel_rows = sqlx::query(
        "SELECT kode_mapel, kelompok, aktif, status_tka FROM mata_pelajaran WHERE LOWER(kode_mapel) = ANY($1)",
    )
    .bind(&kode_unik_lower)
    .fetch_all(&mut *tx)
    .await?;

    struct MapelMeta {
        kode: String,
        kelompok: Option<String>,
        aktif: bool,
        status_tka: StatusTkaMapel,
    }
    let mut mapel_map: HashMap<String, MapelMeta> = HashMap::with_capacity(mapel_rows.len());
    for row in mapel_rows {
        let kode: String = row.try_get("kode_mapel")?;
        let kelompok: Option<String> = row.try_get("kelompok")?;
        let aktif: bool = row.try_get("aktif")?;
        let status_tka_str: String = row.try_get("status_tka")?;
        let status_tka = StatusTkaMapel::dari_str(&status_tka_str).unwrap_or_default();
        mapel_map.insert(
            kode.to_ascii_lowercase(),
            MapelMeta {
                kode,
                kelompok,
                aktif,
                status_tka,
            },
        );
    }

    // 3. Ambil seluruh pemetaan yang sudah ada berdasarkan kode_prodi dalam 1 kueri
    let existing_sql = format!("{SELECT_PEMETAAN_BASE} WHERE pm.kode_prodi = $1");
    let existing_rows = sqlx::query(&existing_sql)
        .bind(&resolved_kode_prodi)
        .fetch_all(&mut *tx)
        .await?;

    let mut existing_map: HashMap<(String, String, String, i32), PemetaanDto> =
        HashMap::with_capacity(existing_rows.len());
    for row in existing_rows {
        let dto = row_to_pemetaan_dto(&row)?;
        let key = (
            dto.jenis_sekolah.as_str().to_string(),
            dto.kurikulum_sma
                .map(|k| k.as_str().to_string())
                .unwrap_or_default(),
            dto.jurusan_sma
                .map(|j| j.as_str().to_string())
                .unwrap_or_default(),
            dto.jurusan_smk_id.unwrap_or(0),
        );
        existing_map.insert(key, dto);
    }

    struct InsertItem {
        idx: usize,
        valid: shared::PemetaanTervalidasi,
        kode_1: String,
        kode_2_opt: Option<String>,
        b2_val: Decimal,
    }

    struct UpdateItem {
        idx: usize,
        id: Uuid,
        sebelum_dto: PemetaanDto,
        valid: shared::PemetaanTervalidasi,
        kode_1: String,
        kode_2_opt: Option<String>,
        b2_val: Decimal,
    }

    let total_items = validated_items.len();
    let mut slots: Vec<Option<PemetaanDto>> = vec![None; total_items];
    let mut to_insert: Vec<InsertItem> = Vec::new();
    let mut to_update: Vec<UpdateItem> = Vec::new();
    let mut jumlah_tidak_berubah = 0usize;

    for (idx, mut valid) in validated_items.into_iter().enumerate() {
        let Some(m1_meta) = mapel_map.get(&valid.kode_mapel_1.to_ascii_lowercase()) else {
            return Err(AppError::validation(
                "Mata Pelajaran 1 tidak ditemukan pada tabel referensi.",
                vec![format!("Kode mata pelajaran \"{}\" tidak terdaftar di tabel referensi.", valid.kode_mapel_1)],
            ));
        };
        if !m1_meta.aktif {
            return Err(AppError::validation(
                "Mata Pelajaran 1 berstatus nonaktif.",
                vec![format!("Mata pelajaran \"{}\" sedang nonaktif.", valid.kode_mapel_1)],
            ));
        }
        let kode_1 = m1_meta.kode.clone();
        let kelompok_1 = m1_meta.kelompok.clone();
        let status_tka_1 = m1_meta.status_tka;

        let (kode_2_opt, kelompok_2_opt, status_tka_2_opt) = if let Some(k2) = valid.kode_mapel_2.as_deref() {
            let Some(m2_meta) = mapel_map.get(&k2.to_ascii_lowercase()) else {
                return Err(AppError::validation(
                    "Mata Pelajaran 2 tidak ditemukan pada tabel referensi.",
                    vec![format!("Kode mata pelajaran \"{k2}\" tidak terdaftar di tabel referensi.")],
                ));
            };
            if !m2_meta.aktif {
                return Err(AppError::validation(
                    "Mata Pelajaran 2 berstatus nonaktif.",
                    vec![format!("Mata pelajaran \"{k2}\" sedang nonaktif.")],
                ));
            }
            if m2_meta.kode.eq_ignore_ascii_case(&kode_1) {
                return Err(AppError::validation(
                    "Mata pelajaran duplikat tidak diizinkan.",
                    vec!["Mata Pelajaran 2 tidak boleh sama dengan Mata Pelajaran 1.".to_string()],
                ));
            }
            (
                Some(m2_meta.kode.clone()),
                m2_meta.kelompok.clone(),
                Some(m2_meta.status_tka),
            )
        } else {
            (None, None, None)
        };

        if !valid.gunakan_validator_tka || !status_tka_1.adalah_mapel_tka() {
            valid.predikat_tka_mapel_1 = PredikatTka::NonPrasyarat;
        }
        if !valid.gunakan_validator_tka
            || kode_2_opt.is_none()
            || !status_tka_2_opt.is_some_and(|s| s.adalah_mapel_tka())
        {
            valid.predikat_tka_mapel_2 = PredikatTka::NonPrasyarat;
        }

        let b2_val = if kode_2_opt.is_none() {
            Decimal::new(0, 2)
        } else {
            valid.bobot_mapel_2
        };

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
            valid.jurusan_smk_id.unwrap_or(0),
        );
        let smk_aktif = resolved_smk_aktif[idx];

        match existing_map.remove(&key) {
            None => {
                if !smk_aktif {
                    let nama = valid.jurusan_smk.as_deref().unwrap_or("-");
                    return Err(AppError::validation(
                        "Jurusan SMK berstatus nonaktif.",
                        vec![format!("Jurusan SMK \"{nama}\" sedang berstatus nonaktif.")],
                    ));
                }
                validasi_kesesuaian_kelompok_mapel(
                    valid.jenis_sekolah,
                    valid.kurikulum_sma,
                    valid.jurusan_sma,
                    &kode_1,
                    kelompok_1.as_deref(),
                    kode_2_opt.as_deref(),
                    kelompok_2_opt.as_deref(),
                )?;
                to_insert.push(InsertItem {
                    idx,
                    valid,
                    kode_1,
                    kode_2_opt,
                    b2_val,
                });
            }
            Some(sebelum_dto) => {
                let tidak_berubah = sebelum_dto.kode_mapel_1 == kode_1
                    && sebelum_dto.kode_mapel_2 == kode_2_opt
                    && sebelum_dto.gunakan_validator_tka == valid.gunakan_validator_tka
                    && sebelum_dto.predikat_tka_mapel_1 == valid.predikat_tka_mapel_1
                    && sebelum_dto.predikat_tka_mapel_2 == valid.predikat_tka_mapel_2
                    && sebelum_dto.bobot_mapel_1 == valid.bobot_mapel_1
                    && sebelum_dto.bobot_mapel_2 == b2_val
                    && sebelum_dto.bobot_prestasi == valid.bobot_prestasi
                    && sebelum_dto.status == valid.status
                    && sebelum_dto.catatan == valid.catatan;

                if tidak_berubah {
                    jumlah_tidak_berubah += 1;
                    slots[idx] = Some(sebelum_dto);
                } else {
                    if !smk_aktif {
                        let nama = valid.jurusan_smk.as_deref().unwrap_or("-");
                        return Err(AppError::validation(
                            "Jurusan SMK berstatus nonaktif.",
                            vec![format!("Jurusan SMK \"{nama}\" sedang berstatus nonaktif.")],
                        ));
                    }
                    validasi_kesesuaian_kelompok_mapel(
                        valid.jenis_sekolah,
                        valid.kurikulum_sma,
                        valid.jurusan_sma,
                        &kode_1,
                        kelompok_1.as_deref(),
                        kode_2_opt.as_deref(),
                        kelompok_2_opt.as_deref(),
                    )?;
                    let id = sebelum_dto.id;
                    to_update.push(UpdateItem {
                        idx,
                        id,
                        sebelum_dto,
                        valid,
                        kode_1,
                        kode_2_opt,
                        b2_val,
                    });
                }
            }
        }
    }

    // 4. Bulk INSERT seluruh jalur baru dalam 1 kueri
    let mut inserted_id_by_pos: Vec<(usize, Uuid)> = Vec::with_capacity(to_insert.len());
    if !to_insert.is_empty() {
        let mut qb = QueryBuilder::<Postgres>::new(
            "INSERT INTO pemetaan_mapel (program_studi_id, kode_prodi, jenis_sekolah, kurikulum_sma, jurusan_sma, jurusan_smk_id, jurusan_smk, kode_mapel_1, kode_mapel_2, bobot_mapel_1, bobot_mapel_2, bobot_prestasi, status, catatan, is_contoh, dibuat_oleh, diubah_oleh, gunakan_validator_tka, predikat_tka_mapel_1, predikat_tka_mapel_2) ",
        );
        qb.push_values(&to_insert, |mut b, item| {
            b.push_bind(resolved_prodi_id)
                .push_bind(resolved_kode_prodi.clone())
                .push_bind(item.valid.jenis_sekolah.as_str().to_string())
                .push_bind(item.valid.kurikulum_sma.map(|k| k.as_str().to_string()))
                .push_bind(item.valid.jurusan_sma.map(|j| j.as_str().to_string()))
                .push_bind(item.valid.jurusan_smk_id)
                .push_bind(item.valid.jurusan_smk.clone())
                .push_bind(item.kode_1.clone())
                .push_bind(item.kode_2_opt.clone())
                .push_bind(item.valid.bobot_mapel_1)
                .push_bind(item.b2_val)
                .push_bind(item.valid.bobot_prestasi)
                .push_bind(item.valid.status.as_str().to_string())
                .push_bind(item.valid.catatan.clone())
                .push_bind(false)
                .push_bind(user.id)
                .push_bind(user.id)
                .push_bind(item.valid.gunakan_validator_tka)
                .push_bind(item.valid.predikat_tka_mapel_1.as_str().to_string())
                .push_bind(item.valid.predikat_tka_mapel_2.as_str().to_string());
        });
        qb.push(" RETURNING id");

        let inserted_ids: Vec<Uuid> = qb.build_query_scalar().fetch_all(&mut *tx).await?;
        if inserted_ids.len() != to_insert.len() {
            return Err(AppError::internal("Gagal memuat seluruh pemetaan baru yang disimpan."));
        }
        for (item, id) in to_insert.iter().zip(inserted_ids) {
            inserted_id_by_pos.push((item.idx, id));
        }
    }

    // 5. Bulk UPDATE seluruh jalur berubah dalam 1 kueri UNNEST
    if !to_update.is_empty() {
        let mut ids: Vec<Uuid> = Vec::with_capacity(to_update.len());
        let mut k1s: Vec<String> = Vec::with_capacity(to_update.len());
        let mut k2s: Vec<Option<String>> = Vec::with_capacity(to_update.len());
        let mut b1s: Vec<Decimal> = Vec::with_capacity(to_update.len());
        let mut b2s: Vec<Decimal> = Vec::with_capacity(to_update.len());
        let mut bps: Vec<Decimal> = Vec::with_capacity(to_update.len());
        let mut statuses: Vec<String> = Vec::with_capacity(to_update.len());
        let mut catatans: Vec<Option<String>> = Vec::with_capacity(to_update.len());
        let mut tka_flags: Vec<bool> = Vec::with_capacity(to_update.len());
        let mut tka_p1s: Vec<String> = Vec::with_capacity(to_update.len());
        let mut tka_p2s: Vec<String> = Vec::with_capacity(to_update.len());

        for item in &to_update {
            ids.push(item.id);
            k1s.push(item.kode_1.clone());
            k2s.push(item.kode_2_opt.clone());
            b1s.push(item.valid.bobot_mapel_1);
            b2s.push(item.b2_val);
            bps.push(item.valid.bobot_prestasi);
            statuses.push(item.valid.status.as_str().to_string());
            catatans.push(item.valid.catatan.clone());
            tka_flags.push(item.valid.gunakan_validator_tka);
            tka_p1s.push(item.valid.predikat_tka_mapel_1.as_str().to_string());
            tka_p2s.push(item.valid.predikat_tka_mapel_2.as_str().to_string());
        }

        sqlx::query(
            "UPDATE pemetaan_mapel AS pm
             SET kode_mapel_1 = v.kode_mapel_1,
                 kode_mapel_2 = v.kode_mapel_2,
                 bobot_mapel_1 = v.bobot_mapel_1,
                 bobot_mapel_2 = v.bobot_mapel_2,
                 bobot_prestasi = v.bobot_prestasi,
                 status = v.status,
                 catatan = v.catatan,
                 gunakan_validator_tka = v.gunakan_validator_tka,
                 predikat_tka_mapel_1 = v.predikat_tka_mapel_1,
                 predikat_tka_mapel_2 = v.predikat_tka_mapel_2,
                 diubah_oleh = $12,
                 diubah_pada = now()
             FROM UNNEST(
                 $1::uuid[], $2::text[], $3::text[],
                 $4::numeric[], $5::numeric[], $6::numeric[],
                 $7::text[], $8::text[],
                 $9::bool[], $10::text[], $11::text[]
             ) AS v(id, kode_mapel_1, kode_mapel_2, bobot_mapel_1, bobot_mapel_2, bobot_prestasi, status, catatan, gunakan_validator_tka, predikat_tka_mapel_1, predikat_tka_mapel_2)
             WHERE pm.id = v.id",
        )
        .bind(&ids)
        .bind(&k1s)
        .bind(&k2s)
        .bind(&b1s)
        .bind(&b2s)
        .bind(&bps)
        .bind(&statuses)
        .bind(&catatans)
        .bind(&tka_flags)
        .bind(&tka_p1s)
        .bind(&tka_p2s)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    }

    // 6. Bulk Fetch seluruh DTO yang ditambah/diperbarui dalam 1 kueri
    let mut mutated_ids: Vec<Uuid> =
        Vec::with_capacity(inserted_id_by_pos.len() + to_update.len());
    for (_, id) in &inserted_id_by_pos {
        mutated_ids.push(*id);
    }
    for item in &to_update {
        mutated_ids.push(item.id);
    }

    let mut fetched_map: HashMap<Uuid, PemetaanDto> = HashMap::with_capacity(mutated_ids.len());
    if !mutated_ids.is_empty() {
        let fetch_sql = format!("{SELECT_PEMETAAN_BASE} WHERE pm.id = ANY($1)");
        let rows = sqlx::query(&fetch_sql)
            .bind(&mutated_ids)
            .fetch_all(&mut *tx)
            .await?;
        for row in rows {
            let dto = row_to_pemetaan_dto(&row)?;
            fetched_map.insert(dto.id, dto);
        }
    }

    // 7. Susun batch audit log & tempatkan hasil sesuai urutan input awal
    let mut log_items: Vec<LogPerubahanBatchItem> =
        Vec::with_capacity(inserted_id_by_pos.len() + to_update.len());
    let mut jumlah_ditambah = 0usize;
    let mut jumlah_diperbarui = 0usize;

    for (idx, id) in inserted_id_by_pos {
        let dto = fetched_map
            .remove(&id)
            .ok_or_else(|| AppError::internal("Gagal memuat pemetaan yang baru dibuat."))?;
        let sesudah = snapshot_pemetaan(&dto);
        let perubahan = hitung_perubahan(&json!({}), &sesudah, PEMETAAN_LABEL_MAP);
        log_items.push(LogPerubahanBatchItem {
            tabel_target: "pemetaan_mapel",
            record_id: id.to_string(),
            aksi: AksiLog::Tambah,
            data_sebelum: None,
            data_sesudah: Some(sesudah),
            daftar_perubahan: serde_json::to_value(&perubahan).unwrap_or(Value::Array(vec![])),
        });
        slots[idx] = Some(dto);
        jumlah_ditambah += 1;
    }

    for item in to_update {
        let sesudah_dto = fetched_map
            .remove(&item.id)
            .ok_or_else(|| AppError::internal("Gagal memuat pemetaan setelah pembaruan."))?;
        let sebelum_val = snapshot_pemetaan(&item.sebelum_dto);
        let sesudah_val = snapshot_pemetaan(&sesudah_dto);
        let perubahan = hitung_perubahan(&sebelum_val, &sesudah_val, PEMETAAN_LABEL_MAP);
        log_items.push(LogPerubahanBatchItem {
            tabel_target: "pemetaan_mapel",
            record_id: item.id.to_string(),
            aksi: AksiLog::Ubah,
            data_sebelum: Some(sebelum_val),
            data_sesudah: Some(sesudah_val),
            daftar_perubahan: serde_json::to_value(&perubahan).unwrap_or(Value::Array(vec![])),
        });
        slots[item.idx] = Some(sesudah_dto);
        jumlah_diperbarui += 1;
    }

    catat_log_perubahan_batch(&mut tx, &user, &log_items).await?;
    tx.commit().await?;

    let hasil = slots
        .into_iter()
        .map(|s| s.ok_or_else(|| AppError::internal("Data hasil pemetaan tidak lengkap.")))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Json(PemetaanBatchResponse {
        jumlah_ditambah,
        jumlah_diperbarui,
        jumlah_tidak_berubah,
        hasil,
    }))
}

pub async fn template_pemetaan(HanyaAdmin(_admin): HanyaAdmin) -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"templat_pemetaan_snbp.csv\"",
            ),
        ],
        templat_csv_pemetaan(),
    )
}

pub async fn import_pemetaan(
    HanyaAdmin(user): HanyaAdmin,
    State(state): State<AppState>,
    Json(req): Json<ImporReferensiRequest>,
) -> Result<Json<ImporReferensiResponse>, AppError> {
    let parsed = parse_csv_pemetaan(&req.isi_csv);
    if !parsed.galat.is_empty() {
        let rincian = parsed
            .galat
            .into_iter()
            .map(|g| format!("Baris {}: {}", g.nomor_baris, g.pesan))
            .collect();
        return Err(AppError::validation(
            "Impor pemetaan dibatalkan karena berkas CSV memuat baris tidak valid.",
            rincian,
        ));
    }

    let mut validated_items: Vec<PemetaanTervalidasi> = Vec::with_capacity(parsed.valid.len());
    for (idx, item) in parsed.valid.iter().enumerate() {
        let nomor_baris = idx + 2;
        match validasi_pemetaan(item) {
            Ok(v) => validated_items.push(v),
            Err(rincian) => {
                let err_msgs = rincian
                    .into_iter()
                    .map(|m| format!("Baris {nomor_baris}: {m}"))
                    .collect();
                return Err(AppError::validation(
                    "Impor pemetaan dibatalkan karena validasi gagal.",
                    err_msgs,
                ));
            }
        }
    }

    let mut tx = state.pool.begin().await?;

    // 1. Resolusi seluruh program studi unik dan periksa kewenangan fakultas
    let mut prodi_kode_lower: Vec<String> = Vec::new();
    let mut prodi_seen = HashSet::new();
    for v in &validated_items {
        let kl = v.kode_prodi.trim().to_ascii_lowercase();
        if prodi_seen.insert(kl.clone()) {
            prodi_kode_lower.push(kl);
        }
    }

    struct ProdiMeta {
        id: Uuid,
        kode: String,
        fakultas_id: Option<i32>,
        aktif: bool,
    }
    let prodi_rows = sqlx::query(
        "SELECT id, kode_prodi, fakultas_id, aktif FROM program_studi WHERE LOWER(kode_prodi) = ANY($1)",
    )
    .bind(&prodi_kode_lower)
    .fetch_all(&mut *tx)
    .await?;

    let mut prodi_map: HashMap<String, ProdiMeta> = HashMap::with_capacity(prodi_rows.len());
    for r in prodi_rows {
        let id: Uuid = r.try_get("id")?;
        let kode: String = r.try_get("kode_prodi")?;
        let fakultas_id: Option<i32> = r.try_get("fakultas_id")?;
        let aktif: bool = r.try_get("aktif")?;
        prodi_map.insert(
            kode.to_ascii_lowercase(),
            ProdiMeta {
                id,
                kode,
                fakultas_id,
                aktif,
            },
        );
    }

    for (idx, v) in validated_items.iter_mut().enumerate() {
        let nomor_baris = idx + 2;
        let Some(pmeta) = prodi_map.get(&v.kode_prodi.trim().to_ascii_lowercase()) else {
            return Err(AppError::validation(
                "Impor pemetaan dibatalkan karena program studi tidak ditemukan.",
                vec![format!(
                    "Baris {nomor_baris}: Kode program studi \"{}\" tidak terdaftar.",
                    v.kode_prodi
                )],
            ));
        };
        if !pmeta.aktif {
            return Err(AppError::validation(
                "Impor pemetaan dibatalkan karena program studi berstatus nonaktif.",
                vec![format!(
                    "Baris {nomor_baris}: Program studi \"{}\" berstatus nonaktif.",
                    pmeta.kode
                )],
            ));
        }
        pastikan_wenang_fakultas(&user, pmeta.fakultas_id)?;
        v.program_studi_id = Some(pmeta.id);
        v.kode_prodi = pmeta.kode.clone();
    }

    // 2. Resolusi jurusan SMK jika ada baris jalur SMK
    struct SmkMeta {
        id: i32,
        nama: String,
        aktif: bool,
    }
    let mut smk_by_id: HashMap<i32, SmkMeta> = HashMap::new();
    let mut smk_by_name: HashMap<String, SmkMeta> = HashMap::new();
    if validated_items
        .iter()
        .any(|v| v.jenis_sekolah == JenisSekolah::Smk)
    {
        let smk_rows = sqlx::query("SELECT jurusan_smk_id, nama_jurusan, aktif FROM jurusan_smk")
            .fetch_all(&mut *tx)
            .await?;
        for r in smk_rows {
            let id: i32 = r.try_get("jurusan_smk_id")?;
            let nama: String = r.try_get("nama_jurusan")?;
            let aktif: bool = r.try_get("aktif")?;
            smk_by_id.insert(
                id,
                SmkMeta {
                    id,
                    nama: nama.clone(),
                    aktif,
                },
            );
            smk_by_name.insert(
                nama.trim().to_ascii_lowercase(),
                SmkMeta { id, nama, aktif },
            );
        }
    }

    let mut resolved_smk_aktif: Vec<bool> = Vec::with_capacity(validated_items.len());
    let mut seen_resolved_keys: HashSet<(String, String, String, String, i32)> =
        HashSet::with_capacity(validated_items.len());
    for (idx, v) in validated_items.iter_mut().enumerate() {
        let nomor_baris = idx + 2;
        if v.jenis_sekolah == JenisSekolah::Smk {
            let meta = if let Some(jid) = v.jurusan_smk_id {
                smk_by_id.get(&jid)
            } else if let Some(ref nama) = v.jurusan_smk {
                smk_by_name.get(&nama.trim().to_ascii_lowercase())
            } else {
                None
            };
            let Some(meta) = meta else {
                return Err(AppError::validation(
                    "Impor pemetaan dibatalkan karena jurusan SMK tidak ditemukan.",
                    vec![format!(
                        "Baris {nomor_baris}: Jurusan SMK tidak terdaftar pada tabel referensi."
                    )],
                ));
            };
            v.jurusan_smk_id = Some(meta.id);
            v.jurusan_smk = Some(meta.nama.clone());
            resolved_smk_aktif.push(meta.aktif);
        } else {
            resolved_smk_aktif.push(true);
        }

        let res_key = (
            v.kode_prodi.to_ascii_lowercase(),
            v.jenis_sekolah.as_str().to_string(),
            v.kurikulum_sma
                .map(|k| k.as_str().to_string())
                .unwrap_or_default(),
            v.jurusan_sma
                .map(|j| j.as_str().to_string())
                .unwrap_or_default(),
            v.jurusan_smk_id.unwrap_or(0),
        );
        if !seen_resolved_keys.insert(res_key) {
            return Err(AppError::validation(
                "Impor pemetaan dibatalkan karena ada jalur duplikat di dalam CSV.",
                vec![format!(
                    "Baris {nomor_baris}: Jalur untuk prodi \"{}\" duplikat dalam berkas CSV.",
                    v.kode_prodi
                )],
            ));
        }
    }

    // 3. Resolusi seluruh mata pelajaran unik dalam 1 kueri
    let mut kode_mapel_lower: Vec<String> = Vec::new();
    let mut mapel_seen = HashSet::new();
    for v in &validated_items {
        let k1 = v.kode_mapel_1.to_ascii_lowercase();
        if mapel_seen.insert(k1.clone()) {
            kode_mapel_lower.push(k1);
        }
        if let Some(k2) = v.kode_mapel_2.as_deref() {
            let k2_low = k2.to_ascii_lowercase();
            if mapel_seen.insert(k2_low.clone()) {
                kode_mapel_lower.push(k2_low);
            }
        }
    }

    struct MapelMeta {
        kode: String,
        kelompok: Option<String>,
        aktif: bool,
        status_tka: StatusTkaMapel,
    }
    let mapel_rows = sqlx::query(
        "SELECT kode_mapel, kelompok, aktif, status_tka FROM mata_pelajaran WHERE LOWER(kode_mapel) = ANY($1)",
    )
    .bind(&kode_mapel_lower)
    .fetch_all(&mut *tx)
    .await?;

    let mut mapel_map: HashMap<String, MapelMeta> = HashMap::with_capacity(mapel_rows.len());
    for row in mapel_rows {
        let kode: String = row.try_get("kode_mapel")?;
        let kelompok: Option<String> = row.try_get("kelompok")?;
        let aktif: bool = row.try_get("aktif")?;
        let status_tka_str: String = row.try_get("status_tka")?;
        let status_tka = StatusTkaMapel::dari_str(&status_tka_str).unwrap_or_default();
        mapel_map.insert(
            kode.to_ascii_lowercase(),
            MapelMeta {
                kode,
                kelompok,
                aktif,
                status_tka,
            },
        );
    }

    // 4. Ambil seluruh pemetaan existing untuk prodi-prodi di CSV
    let resolved_prodi_codes: Vec<String> = prodi_map.values().map(|p| p.kode.clone()).collect();
    let existing_sql = format!("{SELECT_PEMETAAN_BASE} WHERE pm.kode_prodi = ANY($1)");
    let existing_rows = sqlx::query(&existing_sql)
        .bind(&resolved_prodi_codes)
        .fetch_all(&mut *tx)
        .await?;

    let mut existing_map: HashMap<(String, String, String, String, i32), PemetaanDto> =
        HashMap::with_capacity(existing_rows.len());
    for row in existing_rows {
        let dto = row_to_pemetaan_dto(&row)?;
        let key = (
            dto.kode_prodi.to_ascii_lowercase(),
            dto.jenis_sekolah.as_str().to_string(),
            dto.kurikulum_sma
                .map(|k| k.as_str().to_string())
                .unwrap_or_default(),
            dto.jurusan_sma
                .map(|j| j.as_str().to_string())
                .unwrap_or_default(),
            dto.jurusan_smk_id.unwrap_or(0),
        );
        existing_map.insert(key, dto);
    }

    struct ImportInsert {
        valid: PemetaanTervalidasi,
        prodi_id: Uuid,
        kode_1: String,
        kode_2_opt: Option<String>,
        b2_val: Decimal,
    }
    struct ImportUpdate {
        id: Uuid,
        valid: PemetaanTervalidasi,
        kode_1: String,
        kode_2_opt: Option<String>,
        b2_val: Decimal,
    }

    let mut to_insert: Vec<ImportInsert> = Vec::new();
    let mut to_update: Vec<ImportUpdate> = Vec::new();
    let mut jumlah_tidak_berubah = 0usize;

    for (idx, mut valid) in validated_items.into_iter().enumerate() {
        let nomor_baris = idx + 2;
        let Some(m1_meta) = mapel_map.get(&valid.kode_mapel_1.to_ascii_lowercase()) else {
            return Err(AppError::validation(
                "Mata Pelajaran 1 tidak ditemukan pada tabel referensi.",
                vec![format!(
                    "Baris {nomor_baris}: Kode mata pelajaran \"{}\" tidak terdaftar.",
                    valid.kode_mapel_1
                )],
            ));
        };
        if !m1_meta.aktif {
            return Err(AppError::validation(
                "Mata Pelajaran 1 berstatus nonaktif.",
                vec![format!(
                    "Baris {nomor_baris}: Mata pelajaran \"{}\" sedang nonaktif.",
                    valid.kode_mapel_1
                )],
            ));
        }
        let kode_1 = m1_meta.kode.clone();
        let kelompok_1 = m1_meta.kelompok.clone();
        let status_tka_1 = m1_meta.status_tka;

        let (kode_2_opt, kelompok_2_opt, status_tka_2_opt) =
            if let Some(k2) = valid.kode_mapel_2.as_deref() {
                let Some(m2_meta) = mapel_map.get(&k2.to_ascii_lowercase()) else {
                    return Err(AppError::validation(
                        "Mata Pelajaran 2 tidak ditemukan pada tabel referensi.",
                        vec![format!(
                            "Baris {nomor_baris}: Kode mata pelajaran \"{k2}\" tidak terdaftar."
                        )],
                    ));
                };
                if !m2_meta.aktif {
                    return Err(AppError::validation(
                        "Mata Pelajaran 2 berstatus nonaktif.",
                        vec![format!(
                            "Baris {nomor_baris}: Mata pelajaran \"{k2}\" sedang nonaktif."
                        )],
                    ));
                }
                if m2_meta.kode.eq_ignore_ascii_case(&kode_1) {
                    return Err(AppError::validation(
                        "Mata pelajaran duplikat tidak diizinkan.",
                        vec![format!(
                            "Baris {nomor_baris}: Mata Pelajaran 2 tidak boleh sama dengan Mata Pelajaran 1."
                        )],
                    ));
                }
                (
                    Some(m2_meta.kode.clone()),
                    m2_meta.kelompok.clone(),
                    Some(m2_meta.status_tka),
                )
            } else {
                (None, None, None)
            };

        if !valid.gunakan_validator_tka || !status_tka_1.adalah_mapel_tka() {
            valid.predikat_tka_mapel_1 = PredikatTka::NonPrasyarat;
        }
        if !valid.gunakan_validator_tka
            || kode_2_opt.is_none()
            || !status_tka_2_opt.is_some_and(|s| s.adalah_mapel_tka())
        {
            valid.predikat_tka_mapel_2 = PredikatTka::NonPrasyarat;
        }

        let b2_val = if kode_2_opt.is_none() {
            Decimal::new(0, 2)
        } else {
            valid.bobot_mapel_2
        };

        let key = (
            valid.kode_prodi.to_ascii_lowercase(),
            valid.jenis_sekolah.as_str().to_string(),
            valid
                .kurikulum_sma
                .map(|k| k.as_str().to_string())
                .unwrap_or_default(),
            valid
                .jurusan_sma
                .map(|j| j.as_str().to_string())
                .unwrap_or_default(),
            valid.jurusan_smk_id.unwrap_or(0),
        );
        let smk_aktif = resolved_smk_aktif[idx];
        let prodi_id = valid.program_studi_id.unwrap_or_default();

        match existing_map.remove(&key) {
            None => {
                if !smk_aktif {
                    let nama = valid.jurusan_smk.as_deref().unwrap_or("-");
                    return Err(AppError::validation(
                        "Jurusan SMK berstatus nonaktif.",
                        vec![format!(
                            "Baris {nomor_baris}: Jurusan SMK \"{nama}\" sedang berstatus nonaktif."
                        )],
                    ));
                }
                validasi_kesesuaian_kelompok_mapel(
                    valid.jenis_sekolah,
                    valid.kurikulum_sma,
                    valid.jurusan_sma,
                    &kode_1,
                    kelompok_1.as_deref(),
                    kode_2_opt.as_deref(),
                    kelompok_2_opt.as_deref(),
                )?;
                to_insert.push(ImportInsert {
                    valid,
                    prodi_id,
                    kode_1,
                    kode_2_opt,
                    b2_val,
                });
            }
            Some(sebelum_dto) => {
                let tidak_berubah = sebelum_dto.kode_mapel_1 == kode_1
                    && sebelum_dto.kode_mapel_2 == kode_2_opt
                    && sebelum_dto.gunakan_validator_tka == valid.gunakan_validator_tka
                    && sebelum_dto.predikat_tka_mapel_1 == valid.predikat_tka_mapel_1
                    && sebelum_dto.predikat_tka_mapel_2 == valid.predikat_tka_mapel_2
                    && sebelum_dto.bobot_mapel_1 == valid.bobot_mapel_1
                    && sebelum_dto.bobot_mapel_2 == b2_val
                    && sebelum_dto.bobot_prestasi == valid.bobot_prestasi
                    && sebelum_dto.status == valid.status
                    && sebelum_dto.catatan == valid.catatan;

                if tidak_berubah {
                    jumlah_tidak_berubah += 1;
                } else {
                    if !smk_aktif {
                        let nama = valid.jurusan_smk.as_deref().unwrap_or("-");
                        return Err(AppError::validation(
                            "Jurusan SMK berstatus nonaktif.",
                            vec![format!(
                                "Baris {nomor_baris}: Jurusan SMK \"{nama}\" sedang berstatus nonaktif."
                            )],
                        ));
                    }
                    validasi_kesesuaian_kelompok_mapel(
                        valid.jenis_sekolah,
                        valid.kurikulum_sma,
                        valid.jurusan_sma,
                        &kode_1,
                        kelompok_1.as_deref(),
                        kode_2_opt.as_deref(),
                        kelompok_2_opt.as_deref(),
                    )?;
                    to_update.push(ImportUpdate {
                        id: sebelum_dto.id,
                        valid,
                        kode_1,
                        kode_2_opt,
                        b2_val,
                    });
                }
            }
        }
    }

    let jumlah_ditambah = to_insert.len();
    let jumlah_diperbarui = to_update.len();

    for chunk in to_insert.chunks(200) {
        let mut qb = QueryBuilder::<Postgres>::new(
            "INSERT INTO pemetaan_mapel (program_studi_id, kode_prodi, jenis_sekolah, kurikulum_sma, jurusan_sma, jurusan_smk_id, jurusan_smk, kode_mapel_1, kode_mapel_2, bobot_mapel_1, bobot_mapel_2, bobot_prestasi, status, catatan, is_contoh, dibuat_oleh, diubah_oleh, gunakan_validator_tka, predikat_tka_mapel_1, predikat_tka_mapel_2) ",
        );
        qb.push_values(chunk, |mut b, item| {
            b.push_bind(item.prodi_id)
                .push_bind(item.valid.kode_prodi.as_str())
                .push_bind(item.valid.jenis_sekolah.as_str())
                .push_bind(item.valid.kurikulum_sma.map(|k| k.as_str().to_string()))
                .push_bind(item.valid.jurusan_sma.map(|j| j.as_str().to_string()))
                .push_bind(item.valid.jurusan_smk_id)
                .push_bind(item.valid.jurusan_smk.as_deref())
                .push_bind(item.kode_1.as_str())
                .push_bind(item.kode_2_opt.as_deref())
                .push_bind(item.valid.bobot_mapel_1)
                .push_bind(item.b2_val)
                .push_bind(item.valid.bobot_prestasi)
                .push_bind(item.valid.status.as_str())
                .push_bind(item.valid.catatan.as_deref())
                .push_bind(false)
                .push_bind(user.id)
                .push_bind(user.id)
                .push_bind(item.valid.gunakan_validator_tka)
                .push_bind(item.valid.predikat_tka_mapel_1.as_str())
                .push_bind(item.valid.predikat_tka_mapel_2.as_str());
        });
        qb.build().execute(&mut *tx).await?;
    }

    if !to_update.is_empty() {
        let mut ids: Vec<Uuid> = Vec::with_capacity(to_update.len());
        let mut k1s: Vec<String> = Vec::with_capacity(to_update.len());
        let mut k2s: Vec<Option<String>> = Vec::with_capacity(to_update.len());
        let mut b1s: Vec<Decimal> = Vec::with_capacity(to_update.len());
        let mut b2s: Vec<Decimal> = Vec::with_capacity(to_update.len());
        let mut bps: Vec<Decimal> = Vec::with_capacity(to_update.len());
        let mut statuses: Vec<String> = Vec::with_capacity(to_update.len());
        let mut catatans: Vec<Option<String>> = Vec::with_capacity(to_update.len());
        let mut tka_flags: Vec<bool> = Vec::with_capacity(to_update.len());
        let mut tka_p1s: Vec<String> = Vec::with_capacity(to_update.len());
        let mut tka_p2s: Vec<String> = Vec::with_capacity(to_update.len());

        for item in &to_update {
            ids.push(item.id);
            k1s.push(item.kode_1.clone());
            k2s.push(item.kode_2_opt.clone());
            b1s.push(item.valid.bobot_mapel_1);
            b2s.push(item.b2_val);
            bps.push(item.valid.bobot_prestasi);
            statuses.push(item.valid.status.as_str().to_string());
            catatans.push(item.valid.catatan.clone());
            tka_flags.push(item.valid.gunakan_validator_tka);
            tka_p1s.push(item.valid.predikat_tka_mapel_1.as_str().to_string());
            tka_p2s.push(item.valid.predikat_tka_mapel_2.as_str().to_string());
        }

        sqlx::query(
            "UPDATE pemetaan_mapel AS pm
             SET kode_mapel_1 = v.kode_mapel_1,
                 kode_mapel_2 = v.kode_mapel_2,
                 bobot_mapel_1 = v.bobot_mapel_1,
                 bobot_mapel_2 = v.bobot_mapel_2,
                 bobot_prestasi = v.bobot_prestasi,
                 status = v.status,
                 catatan = v.catatan,
                 gunakan_validator_tka = v.gunakan_validator_tka,
                 predikat_tka_mapel_1 = v.predikat_tka_mapel_1,
                 predikat_tka_mapel_2 = v.predikat_tka_mapel_2,
                 is_contoh = FALSE,
                 diubah_oleh = $12,
                 diubah_pada = now()
             FROM UNNEST(
                 $1::uuid[], $2::text[], $3::text[],
                 $4::numeric[], $5::numeric[], $6::numeric[],
                 $7::text[], $8::text[],
                 $9::bool[], $10::text[], $11::text[]
             ) AS v(id, kode_mapel_1, kode_mapel_2, bobot_mapel_1, bobot_mapel_2, bobot_prestasi, status, catatan, gunakan_validator_tka, predikat_tka_mapel_1, predikat_tka_mapel_2)
             WHERE pm.id = v.id",
        )
        .bind(&ids)
        .bind(&k1s)
        .bind(&k2s)
        .bind(&b1s)
        .bind(&b2s)
        .bind(&bps)
        .bind(&statuses)
        .bind(&catatans)
        .bind(&tka_flags)
        .bind(&tka_p1s)
        .bind(&tka_p2s)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    }

    let total_diimpor = jumlah_ditambah + jumlah_diperbarui + jumlah_tidak_berubah;
    let sesudah_val = json!({
        "jumlah_diimpor": total_diimpor,
        "jumlah_ditambah": jumlah_ditambah,
        "jumlah_diperbarui": jumlah_diperbarui,
        "jumlah_tidak_berubah": jumlah_tidak_berubah,
    });
    let perubahan = [PerubahanKolom {
        kolom: "impor_csv".to_string(),
        label: "Impor CSV Pemetaan".to_string(),
        lama: Value::Null,
        baru: json!(format!(
            "{jumlah_ditambah} ditambah, {jumlah_diperbarui} diperbarui, {jumlah_tidak_berubah} tidak berubah"
        )),
    }];
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "pemetaan_mapel",
            record_id: "batch_import",
            aksi: AksiLog::Impor,
            pelaku: &user,
            data_sebelum: None,
            data_sesudah: Some(&sesudah_val),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;

    Ok(Json(ImporReferensiResponse {
        jumlah_diimpor: total_diimpor,
        pesan: format!(
            "Impor pemetaan berhasil: {jumlah_ditambah} ditambah, {jumlah_diperbarui} diperbarui, {jumlah_tidak_berubah} tidak berubah."
        ),
    }))
}
