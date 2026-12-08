use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use backend::config::AppConfig;
use backend::db::{buat_pool, jalankan_migrasi, seed_data_contoh};
use backend::{build_app, AppState};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use std::future::Future;
use tower::ServiceExt;
use uuid::Uuid;

async fn run_isolated<F, Fut>(test_fn: F)
where
    F: FnOnce(axum::Router, PgPool) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    let mut config = AppConfig::from_env().expect("Konfigurasi .env harus valid untuk test integrasi");
    let schema = format!("test_snbp_{}", Uuid::new_v4().simple());
    config.db_schema = schema.clone();
    config.allow_mock_oauth = true;

    let pool = buat_pool(&config.database_url, &schema)
        .await
        .expect("Gagal koneksi ke Supabase PostgreSQL untuk test");
    jalankan_migrasi(&pool, &schema)
        .await
        .expect("Gagal menjalankan migrasi di skema uji");
    seed_data_contoh(&pool)
        .await
        .expect("Gagal menjalankan seed data contoh di skema uji");

    let state = AppState {
        pool: pool.clone(),
        config,
        http: reqwest::Client::new(),
    };
    let app = build_app(state);

    let join = tokio::spawn(test_fn(app, pool.clone()));
    let result = join.await;

    let drop_sql = format!("DROP SCHEMA IF EXISTS \"{schema}\" CASCADE");
    let _ = sqlx::query(&drop_sql).execute(&pool).await;
    pool.close().await;

    if let Err(err) = result {
        if err.is_panic() {
            std::panic::resume_unwind(err.into_panic());
        }
    }
}

fn extract_cookies(headers: &axum::http::HeaderMap) -> String {
    headers
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|s| s.split(';').next())
        .collect::<Vec<_>>()
        .join("; ")
}

async fn body_json(resp: axum::response::Response) -> Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

#[tokio::test]
async fn test_login_nip_sandi_dan_pin_berhasil_serta_lockout_5_gagal() {
    run_isolated(|app, _pool| async move {
        // 1. Login NIP + Kata Sandi berhasil
        let req = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "199005152018032002",
                    "metode": "kata_sandi",
                    "kredensial": "Pengelola#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let cookie_header = extract_cookies(resp.headers());
        assert!(cookie_header.contains("snbp_session="));
        let user = body_json(resp).await;
        assert_eq!(user["peran"], "pengelola");

        // 2. Cek /api/auth/me dengan cookie
        let me_req = Request::builder()
            .method("GET")
            .uri("/api/auth/me")
            .header(header::COOKIE, &cookie_header)
            .body(Body::empty())
            .unwrap();
        let me_resp = app.clone().oneshot(me_req).await.unwrap();
        assert_eq!(me_resp.status(), StatusCode::OK);

        // 3. Login NIP + PIN berhasil untuk Admin
        let pin_req = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "pin",
                    "kredensial": "123456"
                })
                .to_string(),
            ))
            .unwrap();
        let pin_resp = app.clone().oneshot(pin_req).await.unwrap();
        assert_eq!(pin_resp.status(), StatusCode::OK);
        let admin_json = body_json(pin_resp).await;
        assert_eq!(admin_json["peran"], "administrator");

        // 4. Salah sandi 5 kali -> akun terkunci (HTTP 423 Locked)
        for attempt in 1..=5 {
            let bad_req = Request::builder()
                .method("POST")
                .uri("/api/auth/login-nip")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "nip": "199005152018032002",
                        "metode": "kata_sandi",
                        "kredensial": "SalahTerus"
                    })
                    .to_string(),
                ))
                .unwrap();
            let bad_resp = app.clone().oneshot(bad_req).await.unwrap();
            if attempt < 5 {
                assert_eq!(bad_resp.status(), StatusCode::UNAUTHORIZED);
            } else {
                assert_eq!(bad_resp.status(), StatusCode::LOCKED);
            }
        }
    })
    .await;
}

#[tokio::test]
async fn test_google_callback_izinkan_gmail_terdaftar_dan_tolak_belum_terdaftar() {
    run_isolated(|app, pool| async move {
        // Mulai flow PKCE: dapatkan state & cookie snbp_pkce
        let start_req = Request::builder()
            .method("GET")
            .uri("/api/auth/google")
            .body(Body::empty())
            .unwrap();
        let start_resp = app.clone().oneshot(start_req).await.unwrap();
        assert!(start_resp.status().is_redirection());
        let location = start_resp
            .headers()
            .get(header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(!location.contains("hd=untan.ac.id") && !location.contains("hd%3Duntan.ac.id"));
        let pkce_cookie = extract_cookies(start_resp.headers());
        let state_param = location
            .split("state=")
            .nth(1)
            .unwrap()
            .split('&')
            .next()
            .unwrap()
            .to_string();

        // 1. Akun @gmail.com yang belum terdaftar di pengguna -> DITOLAK (403)
        let unreg_req = Request::builder()
            .method("GET")
            .uri(format!(
                "/api/auth/google/callback?code=mock&state={state_param}&mock_email=baru@gmail.com&mock_verified=true&mock_sub=sub-baru"
            ))
            .header(header::COOKIE, &pkce_cookie)
            .header(header::ACCEPT, "application/json")
            .body(Body::empty())
            .unwrap();
        let unreg_resp = app.clone().oneshot(unreg_req).await.unwrap();
        assert_eq!(unreg_resp.status(), StatusCode::FORBIDDEN);
        let count_baru: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM pengguna WHERE email = 'baru@gmail.com'")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count_baru, 0);

        // 2. Akun @gmail.com yang terdaftar & aktif (pengelola.contoh@gmail.com) -> SUKSES
        let start_req2 = Request::builder()
            .method("GET")
            .uri("/api/auth/google")
            .body(Body::empty())
            .unwrap();
        let start_resp2 = app.clone().oneshot(start_req2).await.unwrap();
        let loc2 = start_resp2.headers().get(header::LOCATION).unwrap().to_str().unwrap().to_string();
        let pkce_cookie2 = extract_cookies(start_resp2.headers());
        let state2 = loc2.split("state=").nth(1).unwrap().split('&').next().unwrap();

        let ok_req = Request::builder()
            .method("GET")
            .uri(format!(
                "/api/auth/google/callback?code=mock&state={state2}&mock_email=pengelola.contoh@gmail.com&mock_verified=true&mock_sub=sub-pengelola"
            ))
            .header(header::COOKIE, &pkce_cookie2)
            .header(header::ACCEPT, "application/json")
            .body(Body::empty())
            .unwrap();
        let ok_resp = app.clone().oneshot(ok_req).await.unwrap();
        assert_eq!(ok_resp.status(), StatusCode::OK);
        let session_cookie = extract_cookies(ok_resp.headers());
        assert!(session_cookie.contains("snbp_session="));

        // 3. Nonaktifkan akun pengelola -> login Google ditolak
        sqlx::query("UPDATE pengguna SET aktif = FALSE WHERE email = 'pengelola.contoh@gmail.com'")
            .execute(&pool)
            .await
            .unwrap();
        let start_req3 = Request::builder().method("GET").uri("/api/auth/google").body(Body::empty()).unwrap();
        let start_resp3 = app.clone().oneshot(start_req3).await.unwrap();
        let loc3 = start_resp3.headers().get(header::LOCATION).unwrap().to_str().unwrap().to_string();
        let pkce_cookie3 = extract_cookies(start_resp3.headers());
        let state3 = loc3.split("state=").nth(1).unwrap().split('&').next().unwrap();

        let inactive_req = Request::builder()
            .method("GET")
            .uri(format!(
                "/api/auth/google/callback?code=mock&state={state3}&mock_email=pengelola.contoh@gmail.com&mock_verified=true&mock_sub=sub-pengelola"
            ))
            .header(header::COOKIE, &pkce_cookie3)
            .header(header::ACCEPT, "application/json")
            .body(Body::empty())
            .unwrap();
        let inactive_resp = app.clone().oneshot(inactive_req).await.unwrap();
        assert_eq!(inactive_resp.status(), StatusCode::FORBIDDEN);
    })
    .await;
}

#[tokio::test]
async fn test_rbac_tolak_pengelola_pada_endpoint_admin() {
    run_isolated(|app, _pool| async move {
        // Tanpa login -> 401
        let unauth = Request::builder()
            .method("GET")
            .uri("/api/admin/pengguna")
            .body(Body::empty())
            .unwrap();
        let unauth_resp = app.clone().oneshot(unauth).await.unwrap();
        assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

        // Login sebagai pengelola
        let login_req = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "199005152018032002",
                    "metode": "pin",
                    "kredensial": "654321"
                })
                .to_string(),
            ))
            .unwrap();
        let login_resp = app.clone().oneshot(login_req).await.unwrap();
        assert_eq!(login_resp.status(), StatusCode::OK);
        let cookie = extract_cookies(login_resp.headers());

        // Pengelola mencoba GET /api/admin/pengguna -> 403 Forbidden
        let admin_req = Request::builder()
            .method("GET")
            .uri("/api/admin/pengguna")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap();
        let admin_resp = app.clone().oneshot(admin_req).await.unwrap();
        assert_eq!(admin_resp.status(), StatusCode::FORBIDDEN);
    })
    .await;
}
