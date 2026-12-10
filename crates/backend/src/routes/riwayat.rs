use crate::auth::PenggunaTerautentikasi;
use crate::error::AppError;
use crate::AppState;
use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::Value;
use shared::{LogPerubahanDto, Peran, PerubahanKolom};
use sqlx::Row;

#[derive(Debug, Deserialize)]
pub struct RiwayatFilterQuery {
    pub tabel_target: Option<String>,
    pub aksi: Option<String>,
    pub q: Option<String>,
}

pub async fn list_riwayat(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    Query(filter): Query<RiwayatFilterQuery>,
) -> Result<Json<Vec<LogPerubahanDto>>, AppError> {
    if user.peran != Peran::Administrator && user.fakultas_id.is_none() {
        return Ok(Json(Vec::new()));
    }

    let tabel_target = match user.peran {
        Peran::Administrator => filter
            .tabel_target
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("semua"))
            .map(str::to_string),
        _ => {
            if let Some(ref t) = filter.tabel_target {
                let trimmed = t.trim();
                if !trimmed.is_empty() && trimmed != "pemetaan_mapel" && !trimmed.eq_ignore_ascii_case("semua") {
                    return Err(AppError::forbidden(
                        "Pengguna fakultas hanya dapat melihat riwayat perubahan pemetaan.",
                    ));
                }
            }
            Some("pemetaan_mapel".to_string())
        }
    };

    let aksi = filter
        .aksi
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("semua"))
        .map(|s| s.to_ascii_uppercase());

    if let Some(q_raw) = filter.q.as_deref().map(str::trim) {
        if q_raw.chars().count() > 120 {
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

    let batas_fakultas: Option<i32> = match user.peran {
        Peran::Administrator => None,
        _ => user.fakultas_id,
    };

    let rows = sqlx::query(
        "SELECT l.id, l.tabel_target, l.record_id, l.aksi, l.pengguna_id, l.nip_pelaku, l.nama_pelaku,
                l.data_sebelum, l.data_sesudah, l.daftar_perubahan, l.waktu_perubahan
         FROM log_perubahan l
         LEFT JOIN pengguna p ON p.id = l.pengguna_id
         LEFT JOIN program_studi ps
           ON ps.kode_prodi = COALESCE(l.data_sesudah->>'kode_prodi', l.data_sebelum->>'kode_prodi')
         WHERE ($1::text IS NULL OR l.tabel_target = $1)
           AND ($2::text IS NULL OR l.aksi = $2)
           AND ($3::text IS NULL OR (
                l.nama_pelaku ILIKE $3 ESCAPE '\\'
             OR l.nip_pelaku ILIKE $3 ESCAPE '\\'
             OR l.record_id ILIKE $3 ESCAPE '\\'
             OR COALESCE(l.data_sebelum::text, '') ILIKE $3 ESCAPE '\\'
             OR COALESCE(l.data_sesudah::text, '') ILIKE $3 ESCAPE '\\'
           ))
           AND (
                $4::integer IS NULL
             OR p.fakultas_id = $4
             OR (p.peran = 'administrator' AND ps.fakultas_id = $4)
           )
         ORDER BY l.waktu_perubahan DESC
         LIMIT 200",
    )
    .bind(tabel_target)
    .bind(aksi)
    .bind(q_like)
    .bind(batas_fakultas)
    .fetch_all(&state.pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let daftar_val: Value = row.try_get("daftar_perubahan")?;
        let daftar_perubahan: Vec<PerubahanKolom> =
            serde_json::from_value(daftar_val).unwrap_or_default();

        out.push(LogPerubahanDto {
            id: row.try_get("id")?,
            tabel_target: row.try_get("tabel_target")?,
            record_id: row.try_get("record_id")?,
            aksi: row.try_get("aksi")?,
            pengguna_id: row.try_get::<Option<uuid::Uuid>, _>("pengguna_id")?,
            nip_pelaku: row.try_get("nip_pelaku")?,
            nama_pelaku: row.try_get("nama_pelaku")?,
            data_sebelum: row.try_get("data_sebelum")?,
            data_sesudah: row.try_get("data_sesudah")?,
            daftar_perubahan,
            waktu_perubahan: row.try_get("waktu_perubahan")?,
        });
    }

    Ok(Json(out))
}
