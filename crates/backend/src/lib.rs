pub mod audit;
pub mod auth;
pub mod cache;
pub mod config;
pub mod db;
pub mod error;
pub mod routes;

use crate::cache::AppCache;
use crate::config::AppConfig;
use axum::extract::Request;
use axum::http::{header, HeaderValue};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::Router;
use sqlx::PgPool;
use tower_http::compression::CompressionLayer;
use tower_http::CompressionLevel;
use tower_http::services::{ServeDir, ServeFile};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub http: reqwest::Client,
    pub cache: AppCache,
}

/// Membuat klien HTTP reqwest dengan timeout dan dukungan sertifikat CA kustom dari `SSL_CERT_FILE` / `CURL_CA_BUNDLE`.
pub fn buat_http_client() -> reqwest::Client {
    let mut builder = reqwest::Client::builder().timeout(std::time::Duration::from_secs(20));

    for var_name in ["SSL_CERT_FILE", "CURL_CA_BUNDLE"] {
        let Ok(path) = std::env::var(var_name) else {
            continue;
        };
        let path = path.trim();
        if path.is_empty() {
            continue;
        }
        match std::fs::read_to_string(path) {
            Ok(pem_contents) => {
                let mut rest = pem_contents.as_str();
                while let Some(start) = rest.find("-----BEGIN CERTIFICATE-----") {
                    let after_start = &rest[start..];
                    let Some(end_rel) = after_start.find("-----END CERTIFICATE-----") else {
                        break;
                    };
                    let end = end_rel + "-----END CERTIFICATE-----".len();
                    let block = &after_start[..end];
                    match reqwest::Certificate::from_pem(block.as_bytes()) {
                        Ok(cert) => {
                            builder = builder.add_root_certificate(cert);
                        }
                        Err(e) => {
                            tracing::warn!(
                                "Gagal mem-parsing blok sertifikat CA dari {var_name} ({path}): {e}"
                            );
                        }
                    }
                    rest = &after_start[end..];
                }
                break;
            }
            Err(e) => {
                tracing::warn!("Gagal membaca berkas sertifikat CA dari {var_name} ({path}): {e}");
            }
        }
    }

    builder.build().unwrap_or_else(|_| reqwest::Client::new())
}

async fn set_cache_headers(req: Request, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let is_html = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.starts_with("text/html"));
    if is_html {
        resp.headers_mut().insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache, no-store, must-revalidate"),
        );
        resp.headers_mut()
            .insert(header::PRAGMA, HeaderValue::from_static("no-cache"));
    }
    resp
}

pub fn build_app(state: AppState) -> Router {
    let dist_dir = state.config.frontend_dist_dir.clone();
    let index_file = format!("{dist_dir}/index.html");
    let spa_service = ServeDir::new(&dist_dir).fallback(ServeFile::new(index_file));

    Router::new()
        .nest("/api", routes::build_api_router())
        .fallback_service(spa_service)
        .layer(middleware::from_fn(set_cache_headers))
        .layer(CompressionLayer::new().quality(CompressionLevel::Fastest))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::buat_http_client;

    #[test]
    fn test_buat_http_client_berhasil() {
        let _client = buat_http_client();
    }
}
