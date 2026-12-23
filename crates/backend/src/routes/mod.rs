pub mod auth;
pub mod pemetaan;
pub mod pengguna;
pub mod referensi;
pub mod riwayat;

use crate::AppState;
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use serde_json::json;

pub fn build_api_router() -> Router<AppState> {
    Router::new()
        .route("/health", get(|| async { Json(json!({ "status": "ok" })) }))
        // Auth
        .route("/auth/login-nip", post(auth::login_nip))
        .route("/auth/google", get(auth::google_oauth_start))
        .route("/auth/google/callback", get(auth::google_oauth_callback))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
        .route("/auth/akun", post(auth::update_akun))
        // Pemetaan & Riwayat
        .route("/pemetaan/batch", post(pemetaan::upsert_pemetaan_batch))
        .route("/pemetaan/import", post(pemetaan::import_pemetaan))
        .route("/pemetaan/template.csv", get(pemetaan::template_pemetaan))
        .route(
            "/pemetaan",
            get(pemetaan::list_pemetaan).post(pemetaan::create_pemetaan),
        )
        .route(
            "/pemetaan/{id}",
            get(pemetaan::get_pemetaan)
                .put(pemetaan::update_pemetaan)
                .delete(pemetaan::delete_pemetaan),
        )
        .route(
            "/pemetaan/{id}/status",
            patch(pemetaan::toggle_status_pemetaan),
        )
        .route("/riwayat", get(riwayat::list_riwayat))
        // Referensi (baca untuk semua pengguna login)
        .route("/referensi/fakultas", get(referensi::list_fakultas))
        .route("/referensi/jurusan-smk", get(referensi::list_jurusan_smk))
        .route("/referensi/prodi", get(referensi::list_prodi))
        .route("/referensi/mapel", get(referensi::list_mapel))
        // Admin Referensi & Impor CSV
        .route("/admin/fakultas", post(referensi::create_fakultas))
        .route(
            "/admin/fakultas/{fakultas_id}",
            put(referensi::update_fakultas).delete(referensi::delete_fakultas),
        )
        .route("/admin/jurusan-smk", post(referensi::create_jurusan_smk))
        .route(
            "/admin/jurusan-smk/{jurusan_smk_id}",
            put(referensi::update_jurusan_smk).delete(referensi::delete_jurusan_smk),
        )
        .route("/admin/prodi", post(referensi::create_prodi))
        .route(
            "/admin/prodi/{id}",
            put(referensi::update_prodi).delete(referensi::delete_prodi),
        )
        .route("/admin/prodi/import", post(referensi::import_prodi))
        .route("/admin/prodi/template.csv", get(referensi::template_prodi))
        .route("/admin/mapel", post(referensi::create_mapel))
        .route(
            "/admin/mapel/{kode}",
            put(referensi::update_mapel).delete(referensi::delete_mapel),
        )
        .route("/admin/mapel/import", post(referensi::import_mapel))
        .route("/admin/mapel/template.csv", get(referensi::template_mapel))
        // Admin Pengguna & Pembersihan Data Contoh
        .route(
            "/admin/pengguna",
            get(pengguna::list_pengguna).post(pengguna::create_pengguna),
        )
        .route("/admin/pengguna/{id}", put(pengguna::update_pengguna))
        .route("/admin/data-contoh", delete(pengguna::hapus_data_contoh))
}
