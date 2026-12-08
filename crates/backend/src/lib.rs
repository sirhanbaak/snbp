pub mod audit;
pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod routes;

use crate::config::AppConfig;
use axum::Router;
use sqlx::PgPool;
use tower_http::services::{ServeDir, ServeFile};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub http: reqwest::Client,
}

pub fn build_app(state: AppState) -> Router {
    let dist_dir = state.config.frontend_dist_dir.clone();
    let index_file = format!("{dist_dir}/index.html");
    let spa_service = ServeDir::new(&dist_dir).not_found_service(ServeFile::new(index_file));

    Router::new()
        .nest("/api", routes::build_api_router())
        .fallback_service(spa_service)
        .with_state(state)
}
