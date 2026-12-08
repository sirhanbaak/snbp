pub mod audit;
pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod routes;

use crate::config::AppConfig;
use axum::Router;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub http: reqwest::Client,
}

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .nest("/api", routes::build_api_router())
        .with_state(state)
}
