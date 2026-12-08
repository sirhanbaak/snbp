pub mod auth;
pub mod pemetaan;
pub mod riwayat;

use crate::auth::HanyaAdmin;
use crate::AppState;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde_json::json;

pub fn build_api_router() -> Router<AppState> {
    Router::new()
        .route("/health", get(|| async { Json(json!({ "status": "ok" })) }))
        .route("/auth/login-nip", post(auth::login_nip))
        .route("/auth/google", get(auth::google_oauth_start))
        .route("/auth/google/callback", get(auth::google_oauth_callback))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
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
        .route("/pemetaan/{id}/status", patch(pemetaan::toggle_status_pemetaan))
        .route("/riwayat", get(riwayat::list_riwayat))
        .route(
            "/admin/pengguna",
            get(|HanyaAdmin(_): HanyaAdmin| async { Json(json!([])) }),
        )
}
