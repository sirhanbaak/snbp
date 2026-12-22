pub mod audit;
pub mod auth;
pub mod cache;
pub mod config;
pub mod db;
pub mod error;
pub mod rate_limit;
pub mod routes;

use crate::cache::AppCache;
use crate::config::AppConfig;
use crate::rate_limit::AuthRateLimiter;
use axum::extract::{Request, State};
use axum::http::{header, HeaderName, HeaderValue};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::Router;
use sqlx::PgPool;
use tower_http::compression::CompressionLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::CompressionLevel;

const CSP_HTML_HEADER: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval' 'unsafe-inline'; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com data:; img-src 'self' data: blob:; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'";

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub http: reqwest::Client,
    pub cache: AppCache,
    pub auth_limiter: AuthRateLimiter,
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

/// Berkas aset dari Trunk memakai hash di nama (mis. `frontend-<hash>_bg.wasm`),
/// sehingga isinya tidak pernah berubah untuk nama yang sama.
fn aset_berhash(path: &str) -> bool {
    let Some(nama) = path.rsplit('/').next() else {
        return false;
    };
    let Some((stem, ext)) = nama.rsplit_once('.') else {
        return false;
    };
    if !matches!(ext, "js" | "css" | "wasm") {
        return false;
    }
    let Some((_, hash)) = stem.rsplit_once('-') else {
        return false;
    };
    // Trunk menambahkan akhiran `_bg` pada WASM: `<nama>-<hash hex>_bg.wasm`.
    // Panjang hash Trunk bisa 15-16 karakter, jadi terima 8..=32 karakter hex.
    let hash = hash.trim_end_matches("_bg");
    (8..=32).contains(&hash.len()) && hash.chars().all(|c| c.is_ascii_hexdigit())
}

async fn set_security_and_cache_headers(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );

    if state.config.app_base_url.starts_with("https://") {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }

    let is_html = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.starts_with("text/html"));
    if is_html {
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache, no-store, must-revalidate"),
        );
        headers.insert(header::PRAGMA, HeaderValue::from_static("no-cache"));
        headers.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(CSP_HTML_HEADER),
        );
    } else if aset_berhash(&path) {
        // Aset berhash boleh di-cache lama: muat ulang berikutnya tidak mengunduh WASM lagi.
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=31536000, immutable"),
        );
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
        .layer(middleware::from_fn_with_state(
            state.clone(),
            set_security_and_cache_headers,
        ))
        // Brotli/gzip kualitas 4: WASM ~3 MB turun jauh lebih banyak dengan biaya CPU kecil.
        .layer(CompressionLayer::new().quality(CompressionLevel::Precise(4)))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::buat_http_client;
    use super::aset_berhash;

    #[test]
    fn test_buat_http_client_berhasil() {
        let _client = buat_http_client();
    }

    #[test]
    fn test_aset_berhash_hanya_untuk_nama_berhash() {
        assert!(aset_berhash("/frontend-bf673f3d720e31a_bg.wasm"));
        assert!(aset_berhash("/app-2e472f1abf4f7a25.css"));
        assert!(!aset_berhash("/index.html"));
        assert!(!aset_berhash("/styles/app.css"));
        assert!(!aset_berhash("/"));
    }
}
