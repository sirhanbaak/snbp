use crate::AppState;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;

pub fn build_api_router() -> Router<AppState> {
    Router::new().route("/health", get(|| async { Json(json!({ "status": "ok" })) }))
}
