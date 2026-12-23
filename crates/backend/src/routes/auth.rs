use crate::audit::{catat_log_auth, catat_log_perubahan, hitung_perubahan, CatatLogParams};
use crate::auth::{
    bersihkan_sesi_kedaluwarsa, buat_cookie_sesi, buat_sesi, dummy_verifikasi_kredensial,
    generate_random_token, hapus_cookie, hash_sha256_hex, pkce_code_challenge_s256,
    sign_pkce_cookie, verifikasi_kredensial_hash, verify_pkce_cookie, OptionalPeerIp,
    PenggunaTerautentikasi, PkcePayload, PKCE_COOKIE_NAME, SESSION_COOKIE_NAME,
};
use crate::db::hash_kredensial;
use crate::error::AppError;
use crate::rate_limit::extract_client_key;
use crate::AppState;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Json;
use axum_extra::extract::cookie::{Cookie, SameSite};
use axum_extra::extract::CookieJar;
use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use shared::{
    encode_uri_component, validasi_email, validasi_nip, validasi_pin, AkunUpdateRequest, AksiLog,
    LoginNipRequest, MetodeLogin, MetodeVerifikasiNip, PenggunaRingkas, Peran,
};
use sqlx::Row;
use uuid::Uuid;

pub async fn login_nip(
    State(state): State<AppState>,
    headers: HeaderMap,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    jar: CookieJar,
    Json(req): Json<LoginNipRequest>,
) -> Result<(CookieJar, Json<PenggunaRingkas>), AppError> {
    let client_key = extract_client_key(&headers, peer_ip);
    if let Err(retry_after) = state.auth_limiter.check(&client_key) {
        return Err(AppError::too_many_requests(
            "Terlalu banyak percobaan masuk. Silakan tunggu beberapa saat sebelum mencoba kembali.",
            retry_after,
        ));
    }

    let nip = validasi_nip(&req.nip).map_err(AppError::bad_request)?;
    let kredensial = req.kredensial.trim();
    if kredensial.is_empty() {
        return Err(AppError::bad_request(
            "Kata sandi atau PIN wajib diisi.",
        ));
    }

    let row = sqlx::query(
        "SELECT p.id, p.nip, p.email, p.nama, p.peran, p.fakultas_id,
                f.nama_fakultas, f.kode_fakultas,
                p.kata_sandi_hash, p.pin_hash, p.aktif,
                p.gagal_login_berturut, p.dikunci_sampai, p.is_contoh
         FROM pengguna p
         LEFT JOIN fakultas f ON f.fakultas_id = p.fakultas_id
         WHERE p.nip = $1",
    )
    .bind(&nip)
    .fetch_optional(&state.pool)
    .await?;

    let Some(row) = row else {
        dummy_verifikasi_kredensial(kredensial);
        catat_log_auth(
            &state.pool,
            AksiLog::LoginGagal,
            None,
            &nip,
            "(NIP tidak terdaftar)",
            json!({ "metode": "nip", "alasan": "nip_tidak_ditemukan" }),
        )
        .await;
        return Err(AppError::unauthorized(
            "NIP atau kredensial yang Anda masukkan tidak valid.",
        ));
    };

    let id: Uuid = row.try_get("id")?;
    let nama_pengguna: String = row.try_get("nama")?;
    let aktif: bool = row.try_get("aktif")?;
    if !aktif {
        dummy_verifikasi_kredensial(kredensial);
        catat_log_auth(
            &state.pool,
            AksiLog::LoginGagal,
            Some(id),
            &nip,
            &nama_pengguna,
            json!({ "metode": "nip", "alasan": "akun_nonaktif" }),
        )
        .await;
        return Err(AppError::unauthorized(
            "NIP atau kredensial yang Anda masukkan tidak valid.",
        ));
    }

    let dikunci_sampai: Option<DateTime<Utc>> = row.try_get("dikunci_sampai")?;
    if let Some(until) = dikunci_sampai {
        if until > Utc::now() {
            catat_log_auth(
                &state.pool,
                AksiLog::LoginGagal,
                Some(id),
                &nip,
                &nama_pengguna,
                json!({ "metode": "nip", "alasan": "akun_terkunci" }),
            )
            .await;
            return Err(AppError::locked(
                "Akun dikunci sementara selama 15 menit karena terlalu banyak percobaan gagal.",
            ));
        }
    }

    let (hash_opt, metode_login) = match req.metode {
        MetodeVerifikasiNip::KataSandi => {
            let h: Option<String> = row.try_get("kata_sandi_hash")?;
            (h, MetodeLogin::NipSandi)
        }
        MetodeVerifikasiNip::Pin => {
            let h: Option<String> = row.try_get("pin_hash")?;
            (h, MetodeLogin::NipPin)
        }
    };

    let cocok = hash_opt
        .as_deref()
        .map(|h| verifikasi_kredensial_hash(kredensial, h))
        .unwrap_or(false);

    if !cocok {
        let gagal_sebelum: i32 = row.try_get("gagal_login_berturut")?;
        let gagal_baru = gagal_sebelum + 1;
        if gagal_baru >= 5 {
            let lock_until = Utc::now() + Duration::minutes(15);
            sqlx::query(
                "UPDATE pengguna
                 SET gagal_login_berturut = $1, dikunci_sampai = $2, diubah_pada = now()
                 WHERE id = $3",
            )
            .bind(gagal_baru)
            .bind(lock_until)
            .bind(id)
            .execute(&state.pool)
            .await?;
            catat_log_auth(
                &state.pool,
                AksiLog::LoginGagal,
                Some(id),
                &nip,
                &nama_pengguna,
                json!({ "metode": metode_login.as_str(), "alasan": "kredensial_salah", "terkunci": true }),
            )
            .await;
            return Err(AppError::locked(
                "Akun dikunci sementara selama 15 menit karena 5 kali percobaan gagal berturut-turut.",
            ));
        } else {
            sqlx::query(
                "UPDATE pengguna
                 SET gagal_login_berturut = $1, diubah_pada = now()
                 WHERE id = $2",
            )
            .bind(gagal_baru)
            .bind(id)
            .execute(&state.pool)
            .await?;
            catat_log_auth(
                &state.pool,
                AksiLog::LoginGagal,
                Some(id),
                &nip,
                &nama_pengguna,
                json!({ "metode": metode_login.as_str(), "alasan": "kredensial_salah", "terkunci": false }),
            )
            .await;
            return Err(AppError::unauthorized(
                "NIP atau kredensial yang Anda masukkan tidak valid.",
            ));
        }
    }

    sqlx::query(
        "UPDATE pengguna
         SET gagal_login_berturut = 0, dikunci_sampai = NULL, terakhir_login = now(), diubah_pada = now()
         WHERE id = $1",
    )
    .bind(id)
    .execute(&state.pool)
    .await?;

    let token = buat_sesi(&state.pool, id, metode_login).await?;
    bersihkan_sesi_kedaluwarsa(&state.pool).await;
    catat_log_auth(
        &state.pool,
        AksiLog::Login,
        Some(id),
        &nip,
        &nama_pengguna,
        json!({ "metode": metode_login.as_str() }),
    )
    .await;

    let is_https = state.config.app_base_url.starts_with("https://");
    let cookie = buat_cookie_sesi(token, 12 * 3600, is_https);

    let peran_str: String = row.try_get("peran")?;
    let peran = Peran::dari_str(&peran_str)
        .ok_or_else(|| AppError::internal("Peran pengguna tidak valid."))?;

    let ringkas = PenggunaRingkas {
        id,
        nip: row.try_get("nip")?,
        email: row.try_get("email")?,
        nama: nama_pengguna,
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

    Ok((jar.add(cookie), Json(ringkas)))
}

pub async fn google_oauth_start(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, Redirect), AppError> {
    let state_token = generate_random_token(24);
    let verifier = generate_random_token(32);
    let challenge = pkce_code_challenge_s256(&verifier);

    let payload = PkcePayload {
        state: state_token.clone(),
        verifier,
        exp: (Utc::now() + Duration::minutes(10)).timestamp(),
    };
    let signed = sign_pkce_cookie(&payload, &state.config.session_secret)?;
    let is_https = state.config.app_base_url.starts_with("https://");
    let pkce_cookie = Cookie::build((PKCE_COOKIE_NAME, signed))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .secure(is_https)
        .max_age(::time::Duration::seconds(600))
        .build();

    let redirect_to = format!("{}/api/auth/google/callback", state.config.app_base_url);
    let authorize_url = format!(
        "{}/auth/v1/authorize?provider=google&redirect_to={}&code_challenge={}&code_challenge_method=s256&state={}",
        state.config.supabase_url,
        encode_uri_component(&redirect_to),
        encode_uri_component(&challenge),
        encode_uri_component(&state_token),
    );

    Ok((jar.add(pkce_cookie), Redirect::temporary(&authorize_url)))
}

#[derive(Debug, Deserialize)]
pub struct GoogleCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
    pub error_description: Option<String>,
    pub mock_email: Option<String>,
    pub mock_verified: Option<bool>,
    pub mock_sub: Option<String>,
}

fn wants_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.contains("application/json"))
        .unwrap_or(false)
}

fn callback_error_response(
    headers: &HeaderMap,
    status: StatusCode,
    kode: &'static str,
    pesan: &str,
) -> Response {
    if wants_json(headers) {
        let err = AppError {
            status,
            pesan: pesan.to_string(),
            rincian: Vec::new(),
            retry_after_secs: None,
        };
        err.into_response()
    } else {
        let target = format!("/masuk?error={}", encode_uri_component(kode));
        Redirect::to(&target).into_response()
    }
}

async fn ambil_json_supabase(
    resp_res: Result<reqwest::Response, reqwest::Error>,
    konteks: &str,
    kode_status_gagal: &'static str,
    pesan_status_gagal: &str,
    headers: &HeaderMap,
) -> Result<Value, Response> {
    let resp = match resp_res {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("{konteks}: {e:?}");
            return Err(callback_error_response(
                headers,
                StatusCode::BAD_GATEWAY,
                "supabase_gagal",
                "Gagal menghubungi layanan autentikasi Supabase. Silakan coba lagi.",
            ));
        }
    };

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        let cuplikan: String = body.chars().take(300).collect();
        tracing::warn!("{konteks} ditolak Supabase ({status}): {cuplikan}");
        return Err(callback_error_response(
            headers,
            StatusCode::UNAUTHORIZED,
            kode_status_gagal,
            pesan_status_gagal,
        ));
    }

    match resp.json::<Value>().await {
        Ok(v) => Ok(v),
        Err(e) => {
            tracing::error!("Respons JSON {konteks} tidak valid: {e:?}");
            Err(callback_error_response(
                headers,
                StatusCode::BAD_GATEWAY,
                "supabase_gagal",
                "Gagal menghubungi layanan autentikasi Supabase. Silakan coba lagi.",
            ))
        }
    }
}

pub async fn google_oauth_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    jar: CookieJar,
    Query(query): Query<GoogleCallbackQuery>,
) -> Result<(CookieJar, Response), AppError> {
    let is_https = state.config.app_base_url.starts_with("https://");
    let client_key = extract_client_key(&headers, peer_ip);
    if let Err(retry_after) = state.auth_limiter.check(&client_key) {
        return Err(AppError::too_many_requests(
            "Terlalu banyak percobaan autentikasi. Silakan tunggu beberapa saat.",
            retry_after,
        ));
    }

    if let Some(err_msg) = query.error_description.or(query.error) {
        let cleaned_jar = jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https));
        return Ok((
            cleaned_jar,
            callback_error_response(
                &headers,
                StatusCode::UNAUTHORIZED,
                "oauth_batal",
                &format!("Login Google dibatalkan atau gagal: {err_msg}"),
            ),
        ));
    }

    let Some(pkce_raw) = jar.get(PKCE_COOKIE_NAME).map(|c| c.value().to_string()) else {
        return Ok((
            jar,
            callback_error_response(
                &headers,
                StatusCode::BAD_REQUEST,
                "pkce_kedaluwarsa",
                "Sesi verifikasi PKCE tidak ditemukan atau sudah kedaluwarsa. Silakan ulangi login Google.",
            ),
        ));
    };

    let Some(pkce) = verify_pkce_cookie(&pkce_raw, &state.config.session_secret) else {
        return Ok((
            jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
            callback_error_response(
                &headers,
                StatusCode::BAD_REQUEST,
                "pkce_tidak_valid",
                "Sesi verifikasi PKCE tidak valid. Silakan ulangi login Google.",
            ),
        ));
    };

    let is_mock = state.config.allow_mock_oauth && query.mock_email.is_some();
    if is_mock {
        if query.state.as_deref() != Some(pkce.state.as_str()) {
            return Ok((
                jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
                callback_error_response(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "state_tidak_cocok",
                    "Parameter state OAuth tidak cocok atau tidak ditemukan.",
                ),
            ));
        }
    } else if let Some(ref returned_state) = query.state {
        // Supabase GoTrue PKCE bisa mengonsumsi parameter `state` internalnya sebelum redirect_to,
        // sehingga verifikasi mengandalkan HMAC-signed HttpOnly PKCE S256 code_verifier;
        // bila `state` tetap diteruskan kembali, pastikan nilainya cocok.
        if returned_state != &pkce.state {
            return Ok((
                jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
                callback_error_response(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "state_tidak_cocok",
                    "Parameter state OAuth tidak cocok.",
                ),
            ));
        }
    }

    let (raw_email, email_verified, google_sub) = if is_mock {
        (
            query.mock_email.unwrap_or_default(),
            query.mock_verified.unwrap_or(true),
            query
                .mock_sub
                .unwrap_or_else(|| "mock-google-sub".to_string()),
        )
    } else {
        let Some(code) = query.code.as_deref().filter(|c| !c.trim().is_empty()) else {
            return Ok((
                jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
                callback_error_response(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "kode_kosong",
                    "Kode otorisasi Google tidak ditemukan.",
                ),
            ));
        };

        let token_url = format!("{}/auth/v1/token?grant_type=pkce", state.config.supabase_url);
        let token_res = state
            .http
            .post(&token_url)
            .header("apikey", &state.config.supabase_anon_key)
            .bearer_auth(&state.config.supabase_anon_key)
            .json(&json!({
                "auth_code": code,
                "code_verifier": pkce.verifier,
            }))
            .send()
            .await;

        let token_json = match ambil_json_supabase(
            token_res,
            "Pertukaran token PKCE Supabase Auth",
            "supabase_token_gagal",
            "Gagal memverifikasi kode otorisasi Google melalui Supabase Auth.",
            &headers,
        )
        .await
        {
            Ok(v) => v,
            Err(resp) => {
                return Ok((jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)), resp));
            }
        };
        let Some(access_token) = token_json.get("access_token").and_then(Value::as_str) else {
            return Ok((
                jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
                callback_error_response(
                    &headers,
                    StatusCode::UNAUTHORIZED,
                    "token_tidak_ditemukan",
                    "Token akses Supabase Auth tidak ditemukan.",
                ),
            ));
        };

        let user_url = format!("{}/auth/v1/user", state.config.supabase_url);
        let user_res = state
            .http
            .get(&user_url)
            .header("apikey", &state.config.supabase_anon_key)
            .bearer_auth(access_token)
            .send()
            .await;

        let user_json = match ambil_json_supabase(
            user_res,
            "Pengambilan profil pengguna Supabase Auth",
            "supabase_profil_gagal",
            "Gagal memverifikasi profil pengguna Google di Supabase.",
            &headers,
        )
        .await
        {
            Ok(v) => v,
            Err(resp) => {
                return Ok((jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)), resp));
            }
        };

        let email = user_json
            .get("email")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let sub = user_json
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let verified = user_json.get("email_confirmed_at").is_some_and(|v| !v.is_null())
            || user_json
                .get("user_metadata")
                .and_then(|m| m.get("email_verified"))
                .and_then(Value::as_bool)
                .unwrap_or(false);

        (email, verified, sub)
    };

    if !email_verified {
        return Ok((
            jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
            callback_error_response(
                &headers,
                StatusCode::FORBIDDEN,
                "email_belum_terverifikasi",
                "Email Google belum terverifikasi.",
            ),
        ));
    }

    let email = match validasi_email(&raw_email) {
        Ok(e) => e,
        Err(msg) => {
            return Ok((
                jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
                callback_error_response(&headers, StatusCode::FORBIDDEN, "email_tidak_valid", &msg),
            ));
        }
    };

    let row = sqlx::query(
        "SELECT p.id, p.nip, p.email, p.nama, p.peran, p.fakultas_id,
                f.nama_fakultas, f.kode_fakultas,
                p.google_sub, p.aktif, p.is_contoh
         FROM pengguna p
         LEFT JOIN fakultas f ON f.fakultas_id = p.fakultas_id
         WHERE LOWER(p.email) = LOWER($1)",
    )
    .bind(&email)
    .fetch_optional(&state.pool)
    .await?;

    let Some(row) = row else {
        catat_log_auth(
            &state.pool,
            AksiLog::LoginGagal,
            None,
            &email,
            "(Email belum terdaftar)",
            json!({ "metode": "google", "alasan": "email_belum_terdaftar" }),
        )
        .await;
        return Ok((
            jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
            callback_error_response(
                &headers,
                StatusCode::FORBIDDEN,
                "akun_belum_terdaftar",
                "Akun Google ini belum terdaftar di tabel pengguna. Pendaftaran mandiri tidak tersedia; hubungi Administrator.",
            ),
        ));
    };

    let id: Uuid = row.try_get("id")?;
    let nip_pengguna: String = row.try_get("nip")?;
    let nama_pengguna: String = row.try_get("nama")?;
    let aktif: bool = row.try_get("aktif")?;
    if !aktif {
        catat_log_auth(
            &state.pool,
            AksiLog::LoginGagal,
            Some(id),
            &nip_pengguna,
            &nama_pengguna,
            json!({ "metode": "google", "alasan": "akun_nonaktif" }),
        )
        .await;
        return Ok((
            jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
            callback_error_response(
                &headers,
                StatusCode::FORBIDDEN,
                "akun_nonaktif",
                "Akun pengguna Anda berstatus nonaktif. Hubungi Administrator.",
            ),
        ));
    }

    let existing_sub: Option<String> = row.try_get("google_sub")?;
    if let Some(ref bound_sub) = existing_sub {
        if !google_sub.is_empty() && bound_sub != &google_sub {
            catat_log_auth(
                &state.pool,
                AksiLog::LoginGagal,
                Some(id),
                &nip_pengguna,
                &nama_pengguna,
                json!({ "metode": "google", "alasan": "google_sub_tidak_cocok" }),
            )
            .await;
            return Ok((
                jar.remove(hapus_cookie(PKCE_COOKIE_NAME, is_https)),
                callback_error_response(
                    &headers,
                    StatusCode::FORBIDDEN,
                    "sub_tidak_cocok",
                    "Identitas akun Google tidak cocok dengan akun yang terikat sebelumnya.",
                ),
            ));
        }
    } else if !google_sub.is_empty() {
        sqlx::query(
            "UPDATE pengguna SET google_sub = $1, diubah_pada = now() WHERE id = $2",
        )
        .bind(&google_sub)
        .bind(id)
        .execute(&state.pool)
        .await?;
    }

    sqlx::query("UPDATE pengguna SET terakhir_login = now(), diubah_pada = now() WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;

    let token = buat_sesi(&state.pool, id, MetodeLogin::Google).await?;
    bersihkan_sesi_kedaluwarsa(&state.pool).await;
    catat_log_auth(
        &state.pool,
        AksiLog::Login,
        Some(id),
        &nip_pengguna,
        &nama_pengguna,
        json!({ "metode": MetodeLogin::Google.as_str() }),
    )
    .await;

    let session_cookie = buat_cookie_sesi(token, 12 * 3600, is_https);

    let new_jar = jar
        .remove(hapus_cookie(PKCE_COOKIE_NAME, is_https))
        .add(session_cookie);

    if wants_json(&headers) {
        let peran_str: String = row.try_get("peran")?;
        let peran = Peran::dari_str(&peran_str)
            .ok_or_else(|| AppError::internal("Peran pengguna tidak valid."))?;
        let ringkas = PenggunaRingkas {
            id,
            nip: nip_pengguna,
            email: row.try_get("email")?,
            nama: nama_pengguna,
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
        Ok((new_jar, (StatusCode::OK, Json(ringkas)).into_response()))
    } else {
        Ok((new_jar, Redirect::to("/").into_response()))
    }
}

pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), AppError> {
    let is_https = state.config.app_base_url.starts_with("https://");
    if let Some(cookie) = jar.get(SESSION_COOKIE_NAME) {
        let token_hash = hash_sha256_hex(cookie.value());
        state.cache.invalidate_session(&token_hash);
        if let Ok(Some(row)) = sqlx::query(
            "SELECT p.id, p.nip, p.nama
             FROM sesi_pengguna s
             JOIN pengguna p ON p.id = s.pengguna_id
             WHERE s.token_hash = $1",
        )
        .bind(&token_hash)
        .fetch_optional(&state.pool)
        .await
        {
            if let (Ok(pid), Ok(nip), Ok(nama)) = (
                row.try_get::<Uuid, _>("id"),
                row.try_get::<String, _>("nip"),
                row.try_get::<String, _>("nama"),
            ) {
                catat_log_auth(
                    &state.pool,
                    AksiLog::Logout,
                    Some(pid),
                    &nip,
                    &nama,
                    json!({ "aksi": "logout" }),
                )
                .await;
            }
        }
        sqlx::query("UPDATE sesi_pengguna SET dicabut = TRUE WHERE token_hash = $1")
            .bind(&token_hash)
            .execute(&state.pool)
            .await?;
    }
    Ok((
        jar.remove(hapus_cookie(SESSION_COOKIE_NAME, is_https)),
        StatusCode::NO_CONTENT,
    ))
}

pub async fn me(PenggunaTerautentikasi(user): PenggunaTerautentikasi) -> Json<PenggunaRingkas> {
    Json(user)
}

const AKUN_LABEL_MAP: &[(&str, &str)] = &[
    ("email", "Email Google"),
    ("kata_sandi_diubah", "Kata Sandi"),
    ("pin_diubah", "PIN"),
];

/// Pengguna yang sedang masuk mengubah kredensialnya sendiri: email Google,
/// kata sandi, dan/atau PIN. Wajib mengonfirmasi dengan kata sandi/PIN saat ini
/// bila akun memilikinya (akun yang hanya masuk lewat Google boleh tanpa konfirmasi).
pub async fn update_akun(
    PenggunaTerautentikasi(user): PenggunaTerautentikasi,
    State(state): State<AppState>,
    headers: HeaderMap,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    Json(req): Json<AkunUpdateRequest>,
) -> Result<Json<PenggunaRingkas>, AppError> {
    let client_key = extract_client_key(&headers, peer_ip);
    if let Err(retry_after) = state.auth_limiter.check(&client_key) {
        return Err(AppError::too_many_requests(
            "Terlalu banyak percobaan. Silakan tunggu beberapa saat sebelum mencoba kembali.",
            retry_after,
        ));
    }

    let mut errors: Vec<String> = Vec::new();

    // `email`: None = tidak diubah, Some("") = hapus email, Some(x) = set email baru.
    let email_diminta: Option<Option<String>> = match req.email.as_deref() {
        None => None,
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                Some(None)
            } else {
                match validasi_email(trimmed) {
                    Ok(v) => Some(Some(v)),
                    Err(e) => {
                        errors.push(e);
                        None
                    }
                }
            }
        }
    };

    let sandi_baru = req
        .kata_sandi_baru
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(pw) = sandi_baru {
        if pw.len() < 8 {
            errors.push("Kata sandi baru minimal 8 karakter.".to_string());
        }
    }

    let pin_baru = req
        .pin_baru
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(validasi_pin)
        .transpose()
        .unwrap_or_else(|e| {
            errors.push(e);
            None
        });

    if !errors.is_empty() {
        return Err(AppError::validation("Data akun tidak valid.", errors));
    }

    let email_lama_norm = user
        .email
        .as_deref()
        .map(|e| e.trim().to_ascii_lowercase());
    let email_berubah = match &email_diminta {
        Some(v) => v.as_deref() != email_lama_norm.as_deref(),
        None => false,
    };
    let email_final = match &email_diminta {
        Some(v) => v.clone(),
        None => user.email.clone(),
    };

    if !email_berubah && sandi_baru.is_none() && pin_baru.is_none() {
        return Err(AppError::validation(
            "Tidak ada perubahan yang dikirim.",
            vec!["Ubah minimal salah satu: email Google, kata sandi, atau PIN.".to_string()],
        ));
    }

    let row = sqlx::query("SELECT kata_sandi_hash, pin_hash FROM pengguna WHERE id = $1")
        .bind(user.id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::not_found("Pengguna tidak ditemukan."))?;
    let existing_sandi_hash: Option<String> = row.try_get("kata_sandi_hash")?;
    let existing_pin_hash: Option<String> = row.try_get("pin_hash")?;

    let punya_kredensial_lokal = existing_sandi_hash.is_some() || existing_pin_hash.is_some();
    if punya_kredensial_lokal {
        let kredensial = req.kredensial_saat_ini.trim();
        if kredensial.is_empty() {
            return Err(AppError::validation(
                "Konfirmasi diperlukan.",
                vec![
                    "Masukkan kata sandi atau PIN saat ini untuk mengonfirmasi perubahan."
                        .to_string(),
                ],
            ));
        }
        let cocok = existing_sandi_hash
            .as_deref()
            .map(|h| verifikasi_kredensial_hash(kredensial, h))
            .unwrap_or(false)
            || existing_pin_hash
                .as_deref()
                .map(|h| verifikasi_kredensial_hash(kredensial, h))
                .unwrap_or(false);
        if !cocok {
            return Err(AppError::unauthorized(
                "Kredensial saat ini tidak valid.",
            ));
        }
    }

    let final_sandi_hash = match sandi_baru {
        Some(pw) => Some(hash_kredensial(pw).map_err(AppError::internal)?),
        None => existing_sandi_hash.clone(),
    };
    let final_pin_hash = match pin_baru {
        Some(ref p) => Some(hash_kredensial(p).map_err(AppError::internal)?),
        None => existing_pin_hash.clone(),
    };

    if final_sandi_hash.is_none() && final_pin_hash.is_none() && email_final.is_none() {
        return Err(AppError::validation(
            "Data akun tidak valid.",
            vec![
                "Akun wajib memiliki minimal satu metode masuk (Kata Sandi, PIN, atau Email Google)."
                    .to_string(),
            ],
        ));
    }

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "UPDATE pengguna
         SET email = $1,
             kata_sandi_hash = $2,
             pin_hash = $3,
             google_sub = CASE WHEN $4 = TRUE THEN NULL ELSE google_sub END,
             diubah_pada = now()
         WHERE id = $5",
    )
    .bind(email_final.as_deref())
    .bind(final_sandi_hash.as_deref())
    .bind(final_pin_hash.as_deref())
    .bind(email_berubah)
    .bind(user.id)
    .execute(&mut *tx)
    .await?;

    let sebelum_aman = json!({
        "email": user.email.clone(),
        "kata_sandi_diubah": false,
        "pin_diubah": false,
    });
    let sesudah_aman = json!({
        "email": email_final.clone(),
        "kata_sandi_diubah": sandi_baru.is_some(),
        "pin_diubah": pin_baru.is_some(),
    });
    let perubahan = hitung_perubahan(&sebelum_aman, &sesudah_aman, AKUN_LABEL_MAP);
    catat_log_perubahan(
        &mut tx,
        CatatLogParams {
            tabel_target: "pengguna",
            record_id: &user.id.to_string(),
            aksi: AksiLog::Ubah,
            pelaku: &user,
            data_sebelum: Some(&sebelum_aman),
            data_sesudah: Some(&sesudah_aman),
            daftar_perubahan: &perubahan,
        },
    )
    .await?;

    tx.commit().await?;
    state.cache.clear_sessions();

    let mut ringkas = user;
    ringkas.email = email_final;
    Ok(Json(ringkas))
}
