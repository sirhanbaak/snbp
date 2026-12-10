use serde_json::Value;
use shared::{AksiLog, PenggunaRingkas, PerubahanKolom};
use sqlx::{PgPool, Postgres, QueryBuilder, Transaction};
use uuid::Uuid;

pub struct CatatLogParams<'a> {
    pub tabel_target: &'a str,
    pub record_id: &'a str,
    pub aksi: AksiLog,
    pub pelaku: &'a PenggunaRingkas,
    pub data_sebelum: Option<&'a Value>,
    pub data_sesudah: Option<&'a Value>,
    pub daftar_perubahan: &'a [PerubahanKolom],
}

pub fn hitung_perubahan(
    sebelum: &Value,
    sesudah: &Value,
    label_map: &[(&str, &str)],
) -> Vec<PerubahanKolom> {
    let mut hasil = Vec::new();
    for (kolom, label) in label_map {
        let lama = sebelum.get(*kolom).cloned().unwrap_or(Value::Null);
        let baru = sesudah.get(*kolom).cloned().unwrap_or(Value::Null);
        if lama != baru {
            hasil.push(PerubahanKolom {
                kolom: (*kolom).to_string(),
                label: (*label).to_string(),
                lama,
                baru,
            });
        }
    }
    hasil
}

pub async fn catat_log_perubahan(
    tx: &mut Transaction<'_, Postgres>,
    params: CatatLogParams<'_>,
) -> Result<(), sqlx::Error> {
    let daftar_json = serde_json::to_value(params.daftar_perubahan).unwrap_or(Value::Array(vec![]));
    sqlx::query(
        "INSERT INTO log_perubahan
            (tabel_target, record_id, aksi, pengguna_id, nip_pelaku, nama_pelaku, data_sebelum, data_sesudah, daftar_perubahan)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(params.tabel_target)
    .bind(params.record_id)
    .bind(params.aksi.as_str())
    .bind(params.pelaku.id)
    .bind(&params.pelaku.nip)
    .bind(&params.pelaku.nama)
    .bind(params.data_sebelum)
    .bind(params.data_sesudah)
    .bind(daftar_json)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub struct LogPerubahanBatchItem {
    pub tabel_target: &'static str,
    pub record_id: String,
    pub aksi: AksiLog,
    pub data_sebelum: Option<Value>,
    pub data_sesudah: Option<Value>,
    pub daftar_perubahan: Value,
}

pub async fn catat_log_perubahan_batch(
    tx: &mut Transaction<'_, Postgres>,
    pelaku: &PenggunaRingkas,
    items: &[LogPerubahanBatchItem],
) -> Result<(), sqlx::Error> {
    if items.is_empty() {
        return Ok(());
    }

    let mut qb = QueryBuilder::<Postgres>::new(
        "INSERT INTO log_perubahan (tabel_target, record_id, aksi, pengguna_id, nip_pelaku, nama_pelaku, data_sebelum, data_sesudah, daftar_perubahan) ",
    );
    qb.push_values(items, |mut b, item| {
        b.push_bind(item.tabel_target)
            .push_bind(&item.record_id)
            .push_bind(item.aksi.as_str())
            .push_bind(pelaku.id)
            .push_bind(&pelaku.nip)
            .push_bind(&pelaku.nama)
            .push_bind(&item.data_sebelum)
            .push_bind(&item.data_sesudah)
            .push_bind(&item.daftar_perubahan);
    });
    qb.build().execute(&mut **tx).await?;

    Ok(())
}

/// Mencatat kejadian autentikasi (LOGIN, LOGIN_GAGAL, LOGOUT) secara aman tanpa kredensial mentah.
pub async fn catat_log_auth(
    pool: &PgPool,
    aksi: AksiLog,
    pengguna_id: Option<Uuid>,
    nip: &str,
    nama: &str,
    rincian: Value,
) {
    let record_id = pengguna_id
        .map(|u| u.to_string())
        .unwrap_or_else(|| nip.to_string());
    let res = sqlx::query(
        "INSERT INTO log_perubahan
            (tabel_target, record_id, aksi, pengguna_id, nip_pelaku, nama_pelaku, data_sebelum, data_sesudah, daftar_perubahan)
         VALUES ('pengguna', $1, $2, $3, $4, $5, NULL, $6, '[]'::jsonb)",
    )
    .bind(&record_id)
    .bind(aksi.as_str())
    .bind(pengguna_id)
    .bind(nip)
    .bind(nama)
    .bind(rincian)
    .execute(pool)
    .await;
    if let Err(err) = res {
        tracing::warn!("Gagal mencatat log autentikasi ({}): {err}", aksi.as_str());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_hitung_perubahan_mencatat_field_berubah_saja() {
        let sebelum = json!({
            "kode_mapel_1": "MAT-L",
            "kode_mapel_2": "FIS",
            "bobot_mapel_1": "50.00",
            "bobot_mapel_2": "30.00",
            "bobot_prestasi": "20.00",
            "status": "aktif"
        });
        let sesudah = json!({
            "kode_mapel_1": "MAT-L",
            "kode_mapel_2": "FIS",
            "bobot_mapel_1": "55.00",
            "bobot_mapel_2": "30.00",
            "bobot_prestasi": "15.00",
            "status": "nonaktif"
        });
        let label_map = [
            ("kode_mapel_1", "Mata Pelajaran 1"),
            ("kode_mapel_2", "Mata Pelajaran 2"),
            ("bobot_mapel_1", "Bobot Mapel 1 (%)"),
            ("bobot_mapel_2", "Bobot Mapel 2 (%)"),
            ("bobot_prestasi", "Bobot Prestasi (%)"),
            ("status", "Status"),
        ];

        let diff = hitung_perubahan(&sebelum, &sesudah, &label_map);
        assert_eq!(diff.len(), 3);
        assert_eq!(diff[0].kolom, "bobot_mapel_1");
        assert_eq!(diff[0].label, "Bobot Mapel 1 (%)");
        assert_eq!(diff[0].lama, json!("50.00"));
        assert_eq!(diff[0].baru, json!("55.00"));
        assert_eq!(diff[1].kolom, "bobot_prestasi");
        assert_eq!(diff[2].kolom, "status");
    }
}
