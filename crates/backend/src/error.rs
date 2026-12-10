use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use shared::ApiErrorResponse;

#[derive(Debug)]
pub struct AppError {
    pub status: StatusCode,
    pub pesan: String,
    pub rincian: Vec<String>,
    pub retry_after_secs: Option<u64>,
}

impl AppError {
    pub fn bad_request(pesan: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            pesan: pesan.into(),
            rincian: Vec::new(),
            retry_after_secs: None,
        }
    }

    pub fn validation(pesan: impl Into<String>, rincian: Vec<String>) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            pesan: pesan.into(),
            rincian,
            retry_after_secs: None,
        }
    }

    pub fn unauthorized(pesan: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            pesan: pesan.into(),
            rincian: Vec::new(),
            retry_after_secs: None,
        }
    }

    pub fn forbidden(pesan: impl Into<String>) -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            pesan: pesan.into(),
            rincian: Vec::new(),
            retry_after_secs: None,
        }
    }

    pub fn not_found(pesan: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            pesan: pesan.into(),
            rincian: Vec::new(),
            retry_after_secs: None,
        }
    }

    pub fn conflict(pesan: impl Into<String>) -> Self {
        Self {
            status: StatusCode::CONFLICT,
            pesan: pesan.into(),
            rincian: Vec::new(),
            retry_after_secs: None,
        }
    }

    pub fn locked(pesan: impl Into<String>) -> Self {
        Self {
            status: StatusCode::LOCKED,
            pesan: pesan.into(),
            rincian: Vec::new(),
            retry_after_secs: None,
        }
    }

    pub fn too_many_requests(pesan: impl Into<String>, retry_after_secs: u64) -> Self {
        Self {
            status: StatusCode::TOO_MANY_REQUESTS,
            pesan: pesan.into(),
            rincian: Vec::new(),
            retry_after_secs: Some(retry_after_secs.max(1)),
        }
    }

    pub fn internal(err: impl std::fmt::Display) -> Self {
        tracing::error!("Kesalahan server internal: {err}");
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            pesan: "Terjadi kesalahan pada server. Silakan coba lagi.".to_string(),
            rincian: Vec::new(),
            retry_after_secs: None,
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db_err) = &err {
            if db_err.code().as_deref() == Some("23505") {
                return Self::conflict("Data duplikat terdeteksi dan tidak dapat disimpan.");
            }
            if db_err.code().as_deref() == Some("23503") {
                return Self::conflict(
                    "Data sedang digunakan oleh entri lain dan tidak dapat dihapus atau diubah referensinya.",
                );
            }
            if db_err.code().as_deref() == Some("23514") {
                return Self::validation(
                    "Data melanggar aturan integritas di basis data.",
                    vec![db_err.message().to_string()],
                );
            }
        }
        Self::internal(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = ApiErrorResponse {
            pesan: self.pesan,
            rincian: self.rincian,
        };
        let mut resp = (self.status, Json(body)).into_response();
        if let Some(secs) = self.retry_after_secs {
            if let Ok(val) = HeaderValue::from_str(&secs.to_string()) {
                resp.headers_mut().insert(header::RETRY_AFTER, val);
            }
        }
        resp
    }
}
