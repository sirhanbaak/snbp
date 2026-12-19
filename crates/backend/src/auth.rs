use crate::error::AppError;
use crate::AppState;
use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use shared::{MetodeLogin, PenggunaRingkas, Peran};
use sqlx::{PgPool, Row};
use std::net::{IpAddr, SocketAddr};
use std::sync::OnceLock;
use uuid::Uuid;

pub const SESSION_COOKIE_NAME: &str = "snbp_session";
pub const PKCE_COOKIE_NAME: &str = "snbp_pkce";

type HmacSha256 = Hmac<Sha256>;

static DUMMY_ARGON2_HASH: OnceLock<String> = OnceLock::new();

pub fn verifikasi_kredensial_hash(raw: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(raw.as_bytes(), &parsed)
        .is_ok()
}

/// Menyamakan biaya CPU verifikasi Argon2id saat NIP tidak ditemukan atau nonaktif.
pub fn dummy_verifikasi_kredensial(raw: &str) {
    let dummy = DUMMY_ARGON2_HASH.get_or_init(|| {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(b"dummy-timing-guard", &salt)
            .map(|h| h.to_string())
            .unwrap_or_default()
    });
    if !dummy.is_empty() {
        let _ = verifikasi_kredensial_hash(raw, dummy);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OptionalPeerIp(pub Option<IpAddr>);

impl<S: Send + Sync> FromRequestParts<S> for OptionalPeerIp {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let ip = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ci| ci.0.ip());
        Ok(Self(ip))
    }
}

pub fn generate_random_token(num_bytes: usize) -> String {
    let mut buf = vec![0u8; num_bytes];
    rand::thread_rng().fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(&buf)
}

pub fn hash_sha256_hex(raw: &str) -> String {
    let digest = Sha256::digest(raw.as_bytes());
    hex::encode(digest)
}

pub fn pkce_code_challenge_s256(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PkcePayload {
    pub state: String,
    pub verifier: String,
    pub exp: i64,
}

pub fn sign_pkce_cookie(payload: &PkcePayload, secret: &str) -> Result<String, AppError> {
    let json = serde_json::to_vec(payload).map_err(AppError::internal)?;
    let encoded = URL_SAFE_NO_PAD.encode(json);
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(AppError::internal)?;
    mac.update(encoded.as_bytes());
    let sig = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    Ok(format!("{encoded}.{sig}"))
}

pub fn verify_pkce_cookie(raw: &str, secret: &str) -> Option<PkcePayload> {
    let (encoded, sig_b64) = raw.split_once('.')?;
    let sig_bytes = URL_SAFE_NO_PAD.decode(sig_b64).ok()?;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(encoded.as_bytes());
    mac.verify_slice(&sig_bytes).ok()?;
    let payload_bytes = URL_SAFE_NO_PAD.decode(encoded).ok()?;
    let payload: PkcePayload = serde_json::from_slice(&payload_bytes).ok()?;
    if payload.exp < Utc::now().timestamp() {
        return None;
    }
    Some(payload)
}

pub async fn buat_sesi(
    pool: &PgPool,
    pengguna_id: Uuid,
    metode: MetodeLogin,
) -> Result<String, AppError> {
    let raw_token = generate_random_token(32);
    let token_hash = hash_sha256_hex(&raw_token);
    let kedaluwarsa = Utc::now() + Duration::hours(12);

    sqlx::query(
        "INSERT INTO sesi_pengguna (pengguna_id, token_hash, metode_login, kedaluwarsa_pada)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(pengguna_id)
    .bind(&token_hash)
    .bind(metode.as_str())
    .bind(kedaluwarsa)
    .execute(pool)
    .await?;

    Ok(raw_token)
}

pub fn buat_cookie_sesi(raw_token: String, max_age_secs: i64, is_https: bool) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE_NAME, raw_token))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .secure(is_https)
        .max_age(::time::Duration::seconds(max_age_secs))
        .build()
}

pub fn hapus_cookie(name: &'static str, is_https: bool) -> Cookie<'static> {
    Cookie::build((name, ""))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .secure(is_https)
        .max_age(::time::Duration::seconds(0))
        .build()
}

pub async fn bersihkan_sesi_kedaluwarsa(pool: &PgPool) {
    let res = sqlx::query(
        "DELETE FROM sesi_pengguna
         WHERE kedaluwarsa_pada < now() - INTERVAL '1 day'
            OR (dicabut = TRUE AND dibuat_pada < now() - INTERVAL '1 day')",
    )
    .execute(pool)
    .await;
    if let Err(err) = res {
        tracing::warn!("Gagal membersihkan sesi kedaluwarsa: {err}");
    }
}

#[derive(Debug, Clone)]
pub struct PenggunaTerautentikasi(pub PenggunaRingkas);

#[derive(Debug, Clone)]
pub struct HanyaAdmin(pub PenggunaRingkas);

impl FromRequestParts<AppState> for PenggunaTerautentikasi {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let Some(cookie) = jar.get(SESSION_COOKIE_NAME) else {
            return Err(AppError::unauthorized(
                "Sesi tidak ditemukan. Silakan masuk terlebih dahulu.",
            ));
        };

        let token_hash = hash_sha256_hex(cookie.value());
        if let Some(cached_user) = state.cache.get_session(&token_hash) {
            return Ok(PenggunaTerautentikasi(cached_user));
        }

        let row = crate::db::retry_read_once("cek_sesi_pengguna", || async {
            sqlx::query(
                "SELECT p.id, p.nip, p.email, p.nama, p.peran, p.fakultas_id,
                        f.nama_fakultas, f.kode_fakultas,
                        p.aktif, p.is_contoh, s.kedaluwarsa_pada
                 FROM sesi_pengguna s
                 JOIN pengguna p ON p.id = s.pengguna_id
                 LEFT JOIN fakultas f ON f.fakultas_id = p.fakultas_id
                 WHERE s.token_hash = $1 AND s.dicabut = FALSE",
            )
            .bind(&token_hash)
            .fetch_optional(&state.pool)
            .await
        })
        .await?;

        let Some(row) = row else {
            return Err(AppError::unauthorized(
                "Sesi tidak valid atau telah dicabut. Silakan masuk kembali.",
            ));
        };

        let kedaluwarsa: DateTime<Utc> = row.try_get("kedaluwarsa_pada")?;
        if kedaluwarsa <= Utc::now() {
            return Err(AppError::unauthorized(
                "Sesi Anda telah berakhir. Silakan masuk kembali.",
            ));
        }

        let aktif: bool = row.try_get("aktif")?;
        if !aktif {
            return Err(AppError::unauthorized(
                "Akun pengguna sudah dinonaktifkan.",
            ));
        }

        let peran_str: String = row.try_get("peran")?;
        let peran = Peran::dari_str(&peran_str)
            .ok_or_else(|| AppError::internal("Peran pengguna di basis data tidak valid."))?;

        let user = PenggunaRingkas {
            id: row.try_get("id")?,
            nip: row.try_get("nip")?,
            email: row.try_get("email")?,
            nama: row.try_get("nama")?,
            peran,
            fakultas_id: if peran == Peran::Administrator {
                None
            } else {
                row.try_get("fakultas_id")?
            },
            nama_fakultas: if peran == Peran::Administrator {
                None
            } else {
                row.try_get("nama_fakultas")?
            },
            kode_fakultas: if peran == Peran::Administrator {
                None
            } else {
                row.try_get("kode_fakultas")?
            },
            aktif,
            is_contoh: row.try_get("is_contoh")?,
        };
        state.cache.put_session(token_hash, user.clone(), kedaluwarsa);

        Ok(PenggunaTerautentikasi(user))
    }
}

impl FromRequestParts<AppState> for HanyaAdmin {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let PenggunaTerautentikasi(user) =
            PenggunaTerautentikasi::from_request_parts(parts, state).await?;
        if user.peran != Peran::Administrator {
            return Err(AppError::forbidden(
                "Akses ditolak. Fitur ini hanya tersedia untuk Administrator.",
            ));
        }
        Ok(HanyaAdmin(user))
    }
}
