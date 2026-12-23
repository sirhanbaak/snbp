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

    let join = tokio::spawn({
        let pool = pool.clone();
        let schema = schema.clone();
        let config = config.clone();
        async move {
            jalankan_migrasi(&pool, &schema)
                .await
                .expect("Gagal menjalankan migrasi di skema uji");
            seed_data_contoh(&pool)
                .await
                .expect("Gagal menjalankan seed data contoh di skema uji");

            let auth_max = config.auth_rate_limit_max;
            let state = AppState {
                pool: pool.clone(),
                config,
                http: reqwest::Client::new(),
                cache: backend::cache::AppCache::new(),
                auth_limiter: backend::rate_limit::AuthRateLimiter::new(
                    auth_max,
                    std::time::Duration::from_secs(900),
                ),
            };
            let app = build_app(state);
            test_fn(app, pool).await;
        }
    });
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
        assert_eq!(user["peran"], "staff");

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

#[tokio::test]
async fn test_crud_pemetaan_pencarian_filter_dan_riwayat() {
    run_isolated(|app, pool| async move {
        // Login sebagai pengelola
        let login_req = Request::builder()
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
        let login_resp = app.clone().oneshot(login_req).await.unwrap();
        let cookie = extract_cookies(login_resp.headers());

        // Ambil id prodi 711041 (TEKNIK SIPIL, fakultas_id = 4)
        let si_id: Uuid =
            sqlx::query_scalar("SELECT id FROM program_studi WHERE kode_prodi = '711041'")
                .fetch_one(&pool)
                .await
                .unwrap();

        // 1. Buat pemetaan baru untuk 711041
        let create_req = Request::builder()
            .method("POST")
            .uri("/api/pemetaan")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMA",
                    "kurikulum_sma": "kurtilas",
                    "jurusan_sma": "IPA",
                    "kode_mapel_1": "MAT-L",
                    "kode_mapel_2": "FIS",
                    "bobot_mapel_1": "25,00",
                    "bobot_mapel_2": "15,00",
                    "bobot_prestasi": "10,00",
                    "status": "aktif",
                    "catatan": "Pemetaan awal Teknik Sipil"
                })
                .to_string(),
            ))
            .unwrap();
        let create_resp = app.clone().oneshot(create_req).await.unwrap();
        assert_eq!(create_resp.status(), StatusCode::CREATED);
        let created = body_json(create_resp).await;
        let pemetaan_id = created["id"].as_str().unwrap().to_string();
        assert_eq!(created["kode_prodi"], "711041");
        assert_eq!(created["bobot_mapel_1"], "25.00");

        // 2. Cari & filter berdasarkan prodi / mapel / status
        let list_req = Request::builder()
            .method("GET")
            .uri("/api/pemetaan?q=Sipil&kode_mapel=FIS&status=aktif")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap();
        let list_resp = app.clone().oneshot(list_req).await.unwrap();
        assert_eq!(list_resp.status(), StatusCode::OK);
        let list_json = body_json(list_resp).await;
        assert_eq!(list_json.as_array().unwrap().len(), 1);

        // 3. Ubah pemetaan (bobot & jadi 1 mapel)
        let update_req = Request::builder()
            .method("PUT")
            .uri(format!("/api/pemetaan/{pemetaan_id}"))
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMA",
                    "kurikulum_sma": "km",
                    "jurusan_sma": null,
                    "kode_mapel_1": "MAT-L",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "37,50",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "12,50",
                    "status": "aktif",
                    "catatan": "Diubah ke 1 mapel"
                })
                .to_string(),
            ))
            .unwrap();
        let update_resp = app.clone().oneshot(update_req).await.unwrap();
        assert_eq!(update_resp.status(), StatusCode::OK);
        let updated = body_json(update_resp).await;
        assert_eq!(updated["bobot_mapel_1"], "37.50");
        assert!(updated["kode_mapel_2"].is_null());

        // 4. Toggle status ke nonaktif -> aktif
        let status_req = Request::builder()
            .method("PATCH")
            .uri(format!("/api/pemetaan/{pemetaan_id}/status"))
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "status": "nonaktif" }).to_string()))
            .unwrap();
        let status_resp = app.clone().oneshot(status_req).await.unwrap();
        assert_eq!(status_resp.status(), StatusCode::OK);
        let status_json = body_json(status_resp).await;
        assert_eq!(status_json["status"], "nonaktif");

        // 5. Hapus pemetaan
        let del_req = Request::builder()
            .method("DELETE")
            .uri(format!("/api/pemetaan/{pemetaan_id}"))
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap();
        let del_resp = app.clone().oneshot(del_req).await.unwrap();
        assert_eq!(del_resp.status(), StatusCode::NO_CONTENT);

        // 6. Cek /api/riwayat mencatat TAMBAH, UBAH, UBAH_STATUS, HAPUS
        let log_req = Request::builder()
            .method("GET")
            .uri("/api/riwayat")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap();
        let log_resp = app.clone().oneshot(log_req).await.unwrap();
        assert_eq!(log_resp.status(), StatusCode::OK);
        let logs = body_json(log_resp).await;
        let aksi_list: Vec<&str> = logs
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["record_id"] == pemetaan_id)
            .map(|l| l["aksi"].as_str().unwrap())
            .collect();
        assert!(aksi_list.contains(&"TAMBAH"));
        assert!(aksi_list.contains(&"UBAH"));
        assert!(aksi_list.contains(&"UBAH_STATUS"));
        assert!(aksi_list.contains(&"HAPUS"));
    })
    .await;
}

#[tokio::test]
async fn test_api_tolak_bobot_mapel_2_non_nol_jika_satu_mapel() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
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
        let cookie = extract_cookies(app.clone().oneshot(login_req).await.unwrap().headers());
        let ked_id: Uuid =
            sqlx::query_scalar("SELECT id FROM program_studi WHERE kode_prodi = '711041'")
                .fetch_one(&pool)
                .await
                .unwrap();

        let req = Request::builder()
            .method("POST")
            .uri("/api/pemetaan")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "program_studi_id": ked_id,
                    "jenis_sekolah": "SMA",
                    "kurikulum_sma": "kurtilas",
                    "jurusan_sma": "IPA",
                    "kode_mapel_1": "BIO",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "30.00",
                    "bobot_mapel_2": "5.00",
                    "bobot_prestasi": "15.00",
                    "status": "aktif",
                    "catatan": null
                })
                .to_string(),
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
    })
    .await;
}

#[tokio::test]
async fn test_api_tolak_mapel_duplikat_dan_mapel_non_referensi() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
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
        let cookie = extract_cookies(app.clone().oneshot(login_req).await.unwrap().headers());
        let ked_id: Uuid =
            sqlx::query_scalar("SELECT id FROM program_studi WHERE kode_prodi = '711041'")
                .fetch_one(&pool)
                .await
                .unwrap();

        let dup_req = Request::builder()
            .method("POST")
            .uri("/api/pemetaan")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "program_studi_id": ked_id,
                    "jenis_sekolah": "SMA",
                    "kurikulum_sma": "kurtilas",
                    "jurusan_sma": "IPA",
                    "kode_mapel_1": "BIO",
                    "kode_mapel_2": "BIO",
                    "bobot_mapel_1": "25.00",
                    "bobot_mapel_2": "15.00",
                    "bobot_prestasi": "10.00",
                    "status": "aktif",
                    "catatan": null
                })
                .to_string(),
            ))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(dup_req).await.unwrap().status(),
            StatusCode::UNPROCESSABLE_ENTITY
        );

        let nonref_req = Request::builder()
            .method("POST")
            .uri("/api/pemetaan")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "program_studi_id": ked_id,
                    "jenis_sekolah": "SMK",
                    "kurikulum_sma": null,
                    "jurusan_sma": null,
                    "jurusan_smk": "Teknik Mesin",
                    "kode_mapel_1": "TIDAK-ADA",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "40.00",
                    "bobot_mapel_2": "0.00",
                    "bobot_prestasi": "10.00",
                    "status": "aktif",
                    "catatan": null
                })
                .to_string(),
            ))
            .unwrap();
        let nonref_resp = app.clone().oneshot(nonref_req).await.unwrap();
        assert!(
            nonref_resp.status() == StatusCode::UNPROCESSABLE_ENTITY
                || nonref_resp.status() == StatusCode::BAD_REQUEST
        );
    })
    .await;
}

#[tokio::test]
async fn test_pemetaan_jenis_sekolah_dan_jurusan_unik_per_jalur() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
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
        let cookie = extract_cookies(app.clone().oneshot(login_req).await.unwrap().headers());
        let si_id: Uuid =
            sqlx::query_scalar("SELECT id FROM program_studi WHERE kode_prodi = '711041'")
                .fetch_one(&pool)
                .await
                .unwrap();

        // 1. Buat pemetaan 711041 untuk SMA Jurusan (Kurtilas) IPA -> 201
        let sma_ipa_payload = json!({
            "program_studi_id": si_id,
            "jenis_sekolah": "SMA",
            "kurikulum_sma": "kurtilas",
            "jurusan_sma": "IPA",
            "kode_mapel_1": "MAT-L",
            "kode_mapel_2": "FIS",
            "bobot_mapel_1": "25,00",
            "bobot_mapel_2": "15,00",
            "bobot_prestasi": "10,00",
            "status": "aktif",
            "catatan": null
        });
        let r1 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(sma_ipa_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r1.status(), StatusCode::CREATED);

        // Sisipkan mapel kelompok AGAMA agar sesuai validasi kelompok jurusan AGAMA
        sqlx::query(
            "INSERT INTO mata_pelajaran (kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh)
             VALUES ('PAI', 'Pendidikan Agama Islam', 'AGAMA', 'bukan_mapel_tka', TRUE, FALSE)
             ON CONFLICT (kode_mapel) DO NOTHING",
        )
        .execute(&pool)
        .await
        .unwrap();

        // 1b. Buat pemetaan 711041 untuk SMA/MA Jurusan (Kurtilas) AGAMA -> 201
        let sma_agama_payload = json!({
            "program_studi_id": si_id,
            "jenis_sekolah": "SMA",
            "kurikulum_sma": "kurtilas",
            "jurusan_sma": "AGAMA",
            "kode_mapel_1": "PAI",
            "kode_mapel_2": null,
            "bobot_mapel_1": "40,00",
            "bobot_mapel_2": "0,00",
            "bobot_prestasi": "10,00",
            "status": "aktif",
            "catatan": null
        });
        let r_agama = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(sma_agama_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r_agama.status(), StatusCode::CREATED);

        // 2. Prodi yang sama (SI-S1) dengan SMA Tanpa Jurusan (KM) -> 201
        let r2 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "program_studi_id": si_id,
                            "jenis_sekolah": "SMA",
                            "kurikulum_sma": "km",
                            "jurusan_sma": null,
                            "kode_mapel_1": "MAT-L",
                            "kode_mapel_2": null,
                            "bobot_mapel_1": "40,00",
                            "bobot_mapel_2": "0,00",
                            "bobot_prestasi": "10,00",
                            "status": "aktif",
                            "catatan": null
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r2.status(), StatusCode::CREATED);

        // 3. Prodi yang sama (SI-S1) dengan SMK (Pengembangan Perangkat Lunak dan Gim) -> 201
        let smk_pplg_payload = json!({
            "program_studi_id": si_id,
            "jenis_sekolah": "SMK",
            "kurikulum_sma": null,
            "jurusan_sma": null,
            "jurusan_smk": "Pengembangan Perangkat Lunak dan Gim",
            "kode_mapel_1": "BING",
            "kode_mapel_2": null,
            "bobot_mapel_1": "35,00",
            "bobot_mapel_2": "0,00",
            "bobot_prestasi": "15,00",
            "status": "aktif",
            "catatan": null
        });
        let r3 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(smk_pplg_payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r3.status(), StatusCode::CREATED);

        // 3b. Prodi yang sama (SI-S1) dengan jurusan SMK berbeda -> 201
        let r3b = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "program_studi_id": si_id,
                            "jenis_sekolah": "SMK",
                            "kurikulum_sma": null,
                            "jurusan_sma": null,
                            "jurusan_smk": "Teknik Jaringan Komputer dan Telekomunikasi",
                            "kode_mapel_1": "MAT-L",
                            "kode_mapel_2": null,
                            "bobot_mapel_1": "37,50",
                            "bobot_mapel_2": "0,00",
                            "bobot_prestasi": "12,50",
                            "status": "aktif",
                            "catatan": null
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r3b.status(), StatusCode::CREATED);

        // 4. Duplikat kombinasi persis (SMA IPA & SMK PPLG) -> 409 Conflict
        for dup_payload in [sma_ipa_payload, smk_pplg_payload] {
            let r_dup = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/pemetaan")
                        .header(header::COOKIE, &cookie)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(dup_payload.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(r_dup.status(), StatusCode::CONFLICT);
        }

        // 5. Filter ?jenis_sekolah=SMK hanya mengembalikan baris SMK
        let list_smk = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/pemetaan?jenis_sekolah=SMK")
                    .header(header::COOKIE, &cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list_smk.status(), StatusCode::OK);
        let list_smk_json = body_json(list_smk).await;
        assert_eq!(list_smk_json.as_array().unwrap().len(), 2);
        assert!(list_smk_json
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["jenis_sekolah"] == "SMK"));

        // 6. Kombinasi tidak valid -> 422 Unprocessable Entity
        for bad in [
            json!({
                "program_studi_id": si_id,
                "jenis_sekolah": "SMA",
                "kurikulum_sma": null,
                "jurusan_sma": null,
                "kode_mapel_1": "BIO",
                "kode_mapel_2": null,
                "bobot_mapel_1": "40,00",
                "bobot_mapel_2": "0,00",
                "bobot_prestasi": "10,00",
                "status": "aktif",
                "catatan": null
            }),
            json!({
                "program_studi_id": si_id,
                "jenis_sekolah": "SMA",
                "kurikulum_sma": "kurtilas",
                "jurusan_sma": null,
                "kode_mapel_1": "BIO",
                "kode_mapel_2": null,
                "bobot_mapel_1": "40,00",
                "bobot_mapel_2": "0,00",
                "bobot_prestasi": "10,00",
                "status": "aktif",
                "catatan": null
            }),
            json!({
                "program_studi_id": si_id,
                "jenis_sekolah": "SMA",
                "kurikulum_sma": "km",
                "jurusan_sma": null,
                "jurusan_smk": "Teknik Mesin",
                "kode_mapel_1": "BIO",
                "kode_mapel_2": null,
                "bobot_mapel_1": "40,00",
                "bobot_mapel_2": "0,00",
                "bobot_prestasi": "10,00",
                "status": "aktif",
                "catatan": null
            }),
            json!({
                "program_studi_id": si_id,
                "jenis_sekolah": "SMK",
                "kurikulum_sma": null,
                "jurusan_sma": null,
                "jurusan_smk": null,
                "kode_mapel_1": "BIO",
                "kode_mapel_2": null,
                "bobot_mapel_1": "40,00",
                "bobot_mapel_2": "0,00",
                "bobot_prestasi": "10,00",
                "status": "aktif",
                "catatan": null
            }),
            json!({
                "program_studi_id": si_id,
                "jenis_sekolah": "SMK",
                "kurikulum_sma": null,
                "jurusan_sma": null,
                "jurusan_smk": "Jurusan Tidak Resmi",
                "kode_mapel_1": "BIO",
                "kode_mapel_2": null,
                "bobot_mapel_1": "40,00",
                "bobot_mapel_2": "0,00",
                "bobot_prestasi": "10,00",
                "status": "aktif",
                "catatan": null
            }),
            json!({
                "program_studi_id": si_id,
                "jenis_sekolah": "SMK",
                "kurikulum_sma": null,
                "jurusan_sma": "IPA",
                "jurusan_smk": "Teknik Mesin",
                "kode_mapel_1": "BIO",
                "kode_mapel_2": null,
                "bobot_mapel_1": "40,00",
                "bobot_mapel_2": "0,00",
                "bobot_prestasi": "10,00",
                "status": "aktif",
                "catatan": null
            }),
        ] {
            let resp = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/pemetaan")
                        .header(header::COOKIE, &cookie)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(bad.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
        }
    })
    .await;
}

#[tokio::test]
async fn test_batch_upsert_pemetaan_multi_jalur_per_prodi() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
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
        let cookie = extract_cookies(app.clone().oneshot(login_req).await.unwrap().headers());
        let si_id: Uuid =
            sqlx::query_scalar("SELECT id FROM program_studi WHERE kode_prodi = '711041'")
                .fetch_one(&pool)
                .await
                .unwrap();

        // 1. Batch awal berisi 3 jalur berbeda pada 1 Prodi (711041)
        let batch_1 = json!({
            "program_studi_id": si_id,
            "daftar": [
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMA",
                    "kurikulum_sma": "kurtilas",
                    "jurusan_sma": "IPA",
                    "kode_mapel_1": "MAT-L",
                    "kode_mapel_2": "FIS",
                    "bobot_mapel_1": "25,00",
                    "bobot_mapel_2": "15,00",
                    "bobot_prestasi": "10,00",
                    "status": "aktif",
                    "catatan": null
                },
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMA",
                    "kurikulum_sma": "km",
                    "jurusan_sma": null,
                    "kode_mapel_1": "MAT-L",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "40,00",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "10,00",
                    "status": "aktif",
                    "catatan": null
                },
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMK",
                    "kurikulum_sma": null,
                    "jurusan_sma": null,
                    "jurusan_smk": "Pengembangan Perangkat Lunak dan Gim",
                    "kode_mapel_1": "BING",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "35,00",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "15,00",
                    "status": "aktif",
                    "catatan": null
                }
            ]
        });
        let r1 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(batch_1.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r1.status(), StatusCode::OK);
        let r1_json = body_json(r1).await;
        assert_eq!(r1_json["jumlah_ditambah"], 3);
        assert_eq!(r1_json["jumlah_diperbarui"], 0);

        // 2. Batch kedua: SMA IPA tidak berubah, SMA KM diperbarui, +1 jalur SMK Teknik Mesin baru
        let batch_2 = json!({
            "program_studi_id": si_id,
            "daftar": [
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMA",
                    "kurikulum_sma": "kurtilas",
                    "jurusan_sma": "IPA",
                    "kode_mapel_1": "MAT-L",
                    "kode_mapel_2": "FIS",
                    "bobot_mapel_1": "25,00",
                    "bobot_mapel_2": "15,00",
                    "bobot_prestasi": "10,00",
                    "status": "aktif",
                    "catatan": null
                },
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMA",
                    "kurikulum_sma": "km",
                    "jurusan_sma": null,
                    "kode_mapel_1": "MAT-L",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "37,50",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "12,50",
                    "status": "aktif",
                    "catatan": "Diperbarui lewat batch"
                },
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMK",
                    "kurikulum_sma": null,
                    "jurusan_sma": null,
                    "jurusan_smk": "Teknik Mesin",
                    "kode_mapel_1": "FIS",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "40,00",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "10,00",
                    "status": "aktif",
                    "catatan": null
                }
            ]
        });
        let r2 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(batch_2.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r2.status(), StatusCode::OK);
        let r2_json = body_json(r2).await;
        assert_eq!(r2_json["jumlah_ditambah"], 1);
        assert_eq!(r2_json["jumlah_diperbarui"], 1);
        assert_eq!(r2_json["jumlah_tidak_berubah"], 1);

        // 3. Batch dengan 1 jalur invalid -> 422 atomik (jalur baru pada batch gagal tidak tersimpan)
        let batch_bad = json!({
            "program_studi_id": si_id,
            "daftar": [
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMK",
                    "kurikulum_sma": null,
                    "jurusan_sma": null,
                    "jurusan_smk": "Animasi",
                    "kode_mapel_1": "BING",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "40,00",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "10,00",
                    "status": "aktif",
                    "catatan": null
                },
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMA",
                    "kurikulum_sma": "kurtilas",
                    "jurusan_sma": "BAHASA",
                    "kode_mapel_1": "BING",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "25,00",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "20,00",
                    "status": "aktif",
                    "catatan": null
                }
            ]
        });
        let r_bad = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(batch_bad.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r_bad.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let count_animasi: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pemetaan_mapel WHERE program_studi_id = $1 AND jurusan_smk = 'Animasi'",
        )
        .bind(si_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(count_animasi, 0);

        // 4. Duplikat jalur di dalam satu payload batch -> 422
        let batch_dup = json!({
            "program_studi_id": si_id,
            "daftar": [
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMK",
                    "kurikulum_sma": null,
                    "jurusan_sma": null,
                    "jurusan_smk": "Animasi",
                    "kode_mapel_1": "BING",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "40,00",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "10,00",
                    "status": "aktif",
                    "catatan": null
                },
                {
                    "program_studi_id": si_id,
                    "jenis_sekolah": "SMK",
                    "kurikulum_sma": null,
                    "jurusan_sma": null,
                    "jurusan_smk": "Animasi",
                    "kode_mapel_1": "MAT-L",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "35,00",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "15,00",
                    "status": "aktif",
                    "catatan": null
                }
            ]
        });
        let r_dup = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(batch_dup.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r_dup.status(), StatusCode::UNPROCESSABLE_ENTITY);
    })
    .await;
}

#[tokio::test]
async fn test_impor_mapel_rollback_jika_satu_baris_duplikat() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let cookie = extract_cookies(app.clone().oneshot(login_req).await.unwrap().headers());

        // Baris 1 valid ("GEO"), baris 2 duplikat kode yang sudah ada di seed ("MAT-L") -> harus rollback seluruh batch
        let csv_isi = "kode_mapel;nama_mapel;kelompok;aktif\nGEO;Geografi;IPS;true\nMAT-L;Matematika Duplikat;MIPA;true\n";
        let req = Request::builder()
            .method("POST")
            .uri("/api/admin/mapel/import")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "isi_csv": csv_isi }).to_string()))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);

        // Pastikan baris 1 ("GEO") ikut ter-rollback
        let geo_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM mata_pelajaran WHERE kode_mapel = 'GEO'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(geo_count, 0);
    })
    .await;
}

#[tokio::test]
async fn test_impor_prodi_dan_mapel_sukses_tercatat_di_log() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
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
        let cookie = extract_cookies(app.clone().oneshot(login_req).await.unwrap().headers());

        let csv_mapel = "\u{feff}kode_mapel;nama_mapel;kelompok;aktif\nGEO;Geografi;IPS;ya\nSOS;Sosiologi;IPS;ya\n";
        let req_m = Request::builder()
            .method("POST")
            .uri("/api/admin/mapel/import")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "isi_csv": csv_mapel }).to_string()))
            .unwrap();
        let resp_m = app.clone().oneshot(req_m).await.unwrap();
        assert_eq!(resp_m.status(), StatusCode::OK);
        let body_m = body_json(resp_m).await;
        assert_eq!(body_m["jumlah_diimpor"], 2);

        let csv_prodi = "kode_prodi,nama_prodi,jenjang,fakultas,aktif\nAK-S1,Akuntansi,S1,Fakultas Ekonomi dan Bisnis,true\n";
        let req_p = Request::builder()
            .method("POST")
            .uri("/api/admin/prodi/import")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "isi_csv": csv_prodi }).to_string()))
            .unwrap();
        let resp_p = app.clone().oneshot(req_p).await.unwrap();
        assert_eq!(resp_p.status(), StatusCode::OK);

        let log_impor: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM log_perubahan WHERE aksi = 'IMPOR'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(log_impor, 2);
    })
    .await;
}

#[tokio::test]
async fn test_admin_kelola_pengguna_dan_hapus_data_contoh() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let cookie = extract_cookies(app.clone().oneshot(login_req).await.unwrap().headers());

        // 1. Admin tambah pengguna resmi baru (is_contoh = FALSE)
        let create_u = Request::builder()
            .method("POST")
            .uri("/api/admin/pengguna")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "199501012020121005",
                    "email": "resmi.pengelola@gmail.com",
                    "nama": "Budi Santoso",
                    "peran": "staff",
                    "fakultas_id": 4,
                    "kata_sandi": "Rahasia#2026",
                    "pin": "789012",
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        let create_resp = app.clone().oneshot(create_u).await.unwrap();
        assert_eq!(create_resp.status(), StatusCode::CREATED);

        // Pastikan hash tidak pernah bocor ke log_perubahan
        let log_teks: String = sqlx::query_scalar(
            "SELECT COALESCE(data_sesudah::text, '') FROM log_perubahan WHERE tabel_target = 'pengguna' ORDER BY waktu_perubahan DESC LIMIT 1",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(!log_teks.contains("kata_sandi_hash"));
        assert!(!log_teks.contains("pin_hash"));
        assert!(!log_teks.contains("Rahasia#2026"));

        // 2. Login dengan pengguna baru memakai PIN
        let new_login = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "199501012020121005",
                    "metode": "pin",
                    "kredensial": "789012"
                })
                .to_string(),
            ))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(new_login).await.unwrap().status(),
            StatusCode::OK
        );

        // 3. Jika belum ada Administrator resmi (non-contoh), pembersihan data contoh harus ditolak (409)
        let clear_blocked = Request::builder()
            .method("DELETE")
            .uri("/api/admin/data-contoh")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            app.clone().oneshot(clear_blocked).await.unwrap().status(),
            StatusCode::CONFLICT
        );

        // 4. Buat Administrator resmi (is_contoh = FALSE), login sebagai admin resmi, lalu bersihkan data contoh
        let create_admin_resmi = Request::builder()
            .method("POST")
            .uri("/api/admin/pengguna")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "197901012005011009",
                    "email": "admin.resmi@gmail.com",
                    "nama": "Admin Resmi",
                    "peran": "administrator",
                    "kata_sandi": "AdminResmi#2026",
                    "pin": "112233",
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(create_admin_resmi).await.unwrap().status(),
            StatusCode::CREATED
        );

        let login_resmi = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "197901012005011009",
                    "metode": "kata_sandi",
                    "kredensial": "AdminResmi#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let resmi_cookie = extract_cookies(app.clone().oneshot(login_resmi).await.unwrap().headers());

        let clear_req = Request::builder()
            .method("DELETE")
            .uri("/api/admin/data-contoh")
            .header(header::COOKIE, &resmi_cookie)
            .body(Body::empty())
            .unwrap();
        let clear_resp = app.clone().oneshot(clear_req).await.unwrap();
        assert_eq!(clear_resp.status(), StatusCode::OK);

        let log_cleanup: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM log_perubahan WHERE record_id = 'hapus_data_contoh' AND aksi = 'HAPUS'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(log_cleanup, 1);

        let sisa_contoh: i64 = sqlx::query_scalar(
            "SELECT (SELECT COUNT(*) FROM pemetaan_mapel WHERE is_contoh)
                  + (SELECT COUNT(*) FROM program_studi WHERE is_contoh)
                  + (SELECT COUNT(*) FROM mata_pelajaran WHERE is_contoh)
                  + (SELECT COUNT(*) FROM pengguna WHERE is_contoh)",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(sisa_contoh, 0);

        let sisa_resmi: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pengguna WHERE nip IN ('199501012020121005', '197901012005011009')",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(sisa_resmi, 2);
    })
    .await;
}

#[tokio::test]
async fn test_update_pengguna_reset_google_sub_dan_wajib_minimal_satu_metode_login() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let cookie = extract_cookies(app.clone().oneshot(login_req).await.unwrap().headers());

        // Buat pengguna Google-only dengan google_sub terikat
        let create_req = Request::builder()
            .method("POST")
            .uri("/api/admin/pengguna")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "199601012022031001",
                    "email": "awal.google@gmail.com",
                    "nama": "User Google",
                    "peran": "staff",
                    "fakultas_id": 4,
                    "kata_sandi": null,
                    "pin": null,
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        let created = body_json(app.clone().oneshot(create_req).await.unwrap()).await;
        let user_id = created["id"].as_str().unwrap();

        sqlx::query("UPDATE pengguna SET google_sub = 'sub-lama-123' WHERE id = $1::uuid")
            .bind(user_id)
            .execute(&pool)
            .await
            .unwrap();

        // Menghapus email pada pengguna Google-only tanpa sandi/PIN harus ditolak (422)
        let kosongkan_email = Request::builder()
            .method("PUT")
            .uri(format!("/api/admin/pengguna/{user_id}"))
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "199601012022031001",
                    "email": null,
                    "nama": "User Google",
                    "peran": "staff",
                    "fakultas_id": 4,
                    "kata_sandi": null,
                    "pin": null,
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(kosongkan_email).await.unwrap().status(),
            StatusCode::UNPROCESSABLE_ENTITY
        );

        // Mengubah email harus mereset google_sub ke NULL
        let ubah_email = Request::builder()
            .method("PUT")
            .uri(format!("/api/admin/pengguna/{user_id}"))
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "199601012022031001",
                    "email": "baru.google@gmail.com",
                    "nama": "User Google",
                    "peran": "staff",
                    "fakultas_id": 4,
                    "kata_sandi": null,
                    "pin": null,
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        let ubah_resp = app.clone().oneshot(ubah_email).await.unwrap();
        assert_eq!(ubah_resp.status(), StatusCode::OK);
        let ubah_json = body_json(ubah_resp).await;
        assert_eq!(ubah_json["terhubung_google"], false);
    })
    .await;
}

#[tokio::test]
async fn test_referensi_tolak_kode_duplikat_beda_kapital() {
    run_isolated(|app, _pool| async move {
        let login_req = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let cookie = extract_cookies(app.clone().oneshot(login_req).await.unwrap().headers());

        // "mat-l" bentrok case-insensitive dengan "MAT-L" yang sudah ada
        let req_m = Request::builder()
            .method("POST")
            .uri("/api/admin/mapel")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "kode_mapel": "mat-l",
                    "nama_mapel": "Matematika Lain",
                    "kelompok": "MIPA",
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(req_m).await.unwrap().status(),
            StatusCode::CONFLICT
        );

        let req_p = Request::builder()
            .method("POST")
            .uri("/api/admin/prodi")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "kode_prodi": "ti-s1",
                    "nama_prodi": "Teknik Informatika Duplikat",
                    "jenjang": "S1",
                    "fakultas": "FT",
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(req_p).await.unwrap().status(),
            StatusCode::CONFLICT
        );
    })
    .await;
}

#[tokio::test]
async fn test_upsert_pemetaan_batch_50_smk_cepat_dan_idempoten() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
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
        let login_resp = app.clone().oneshot(login_req).await.unwrap();
        let cookie = extract_cookies(login_resp.headers());

        let prodi_id: Uuid =
            sqlx::query_scalar("SELECT id FROM program_studi WHERE kode_prodi = '711055'")
                .fetch_one(&pool)
                .await
                .unwrap();

        let mut daftar = Vec::with_capacity(51);
        daftar.push(json!({
            "program_studi_id": prodi_id,
            "jenis_sekolah": "SMA",
            "kurikulum_sma": "kurtilas",
            "jurusan_sma": "IPA",
            "jurusan_smk": null,
            "kode_mapel_1": "BIO",
            "kode_mapel_2": "KIM",
            "bobot_mapel_1": "20,00",
            "bobot_mapel_2": "20,00",
            "bobot_prestasi": "10,00",
            "status": "aktif",
            "catatan": "Batch awal SMA IPA"
        }));

        for smk in shared::DAFTAR_JURUSAN_SMK {
            daftar.push(json!({
                "program_studi_id": prodi_id,
                "jenis_sekolah": "SMK",
                "kurikulum_sma": null,
                "jurusan_sma": null,
                "jurusan_smk": smk,
                "kode_mapel_1": "MAT-L",
                "kode_mapel_2": null,
                "bobot_mapel_1": "35,00",
                "bobot_mapel_2": "0,00",
                "bobot_prestasi": "15,00",
                "status": "aktif",
                "catatan": "Seragam SMK"
            }));
        }
        assert_eq!(daftar.len(), 51);

        // 1. Insert 51 jalur sekaligus (1 SMA + 50 SMK)
        let batch_req_1 = Request::builder()
            .method("POST")
            .uri("/api/pemetaan/batch")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "program_studi_id": prodi_id,
                    "daftar": daftar
                })
                .to_string(),
            ))
            .unwrap();
        let batch_resp_1 = app.clone().oneshot(batch_req_1).await.unwrap();
        assert_eq!(batch_resp_1.status(), StatusCode::OK);
        let body_1 = body_json(batch_resp_1).await;
        assert_eq!(body_1["jumlah_ditambah"], 51);
        assert_eq!(body_1["jumlah_diperbarui"], 0);
        assert_eq!(body_1["jumlah_tidak_berubah"], 0);
        assert_eq!(body_1["hasil"].as_array().unwrap().len(), 51);

        let log_tambah_cnt: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM log_perubahan WHERE tabel_target = 'pemetaan_mapel' AND aksi = 'TAMBAH'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(log_tambah_cnt, 51);

        // 2. Kirim ulang 51 jalur dengan 2 baris diubah & 49 baris tidak berubah
        daftar[0]["bobot_mapel_1"] = json!("22,50");
        daftar[0]["bobot_mapel_2"] = json!("17,50");
        daftar[50]["kode_mapel_2"] = json!("FIS");
        daftar[50]["bobot_mapel_1"] = json!("25,00");
        daftar[50]["bobot_mapel_2"] = json!("15,00");
        daftar[50]["bobot_prestasi"] = json!("10,00");

        let batch_req_2 = Request::builder()
            .method("POST")
            .uri("/api/pemetaan/batch")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "program_studi_id": prodi_id,
                    "daftar": daftar
                })
                .to_string(),
            ))
            .unwrap();
        let batch_resp_2 = app.clone().oneshot(batch_req_2).await.unwrap();
        assert_eq!(batch_resp_2.status(), StatusCode::OK);
        let body_2 = body_json(batch_resp_2).await;
        assert_eq!(body_2["jumlah_ditambah"], 0);
        assert_eq!(body_2["jumlah_diperbarui"], 2);
        assert_eq!(body_2["jumlah_tidak_berubah"], 49);
        assert_eq!(body_2["hasil"].as_array().unwrap().len(), 51);
        assert_eq!(body_2["hasil"][0]["bobot_mapel_1"], "22.50");
        assert_eq!(body_2["hasil"][50]["kode_mapel_2"], "FIS");

        let log_ubah_cnt: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM log_perubahan WHERE tabel_target = 'pemetaan_mapel' AND aksi = 'UBAH'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(log_ubah_cnt, 2);
    })
    .await;
}

#[tokio::test]
async fn test_referensi_fakultas_dan_relasi_prodi() {
    run_isolated(|app, _pool| async move {
        let login_req = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let login_resp = app.clone().oneshot(login_req).await.unwrap();
        let cookie = extract_cookies(login_resp.headers());

        // 1. Cek GET /api/referensi/fakultas memuat 9 fakultas resmi dari fakultas.csv (ID 1..9)
        let list_req = Request::builder()
            .method("GET")
            .uri("/api/referensi/fakultas")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap();
        let list_resp = app.clone().oneshot(list_req).await.unwrap();
        assert_eq!(list_resp.status(), StatusCode::OK);
        let list_json = body_json(list_resp).await;
        let arr = list_json.as_array().unwrap();
        assert_eq!(arr.len(), 9);
        assert_eq!(arr[0]["fakultas_id"], 1);
        assert_eq!(arr[0]["nama_fakultas"], "HUKUM");
        assert_eq!(arr[0]["kode_fakultas"], "A");
        assert_eq!(arr[8]["fakultas_id"], 9);
        assert_eq!(arr[8]["nama_fakultas"], "KEDOKTERAN");
        assert_eq!(arr[8]["kode_fakultas"], "I");

        // 2. Tambah & ubah fakultas baru lewat /api/admin/fakultas
        let create_fak = Request::builder()
            .method("POST")
            .uri("/api/admin/fakultas")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "fakultas_id": 10,
                    "nama_fakultas": "PASCASARJANA",
                    "kode_fakultas": "J",
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        let create_fak_resp = app.clone().oneshot(create_fak).await.unwrap();
        assert_eq!(create_fak_resp.status(), StatusCode::CREATED);

        // 3. Buat Program Studi dengan fakultas_id = 4 (TEKNIK) tanpa perlu ketik manual nama fakultas
        let create_prodi = Request::builder()
            .method("POST")
            .uri("/api/admin/prodi")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "kode_prodi": "TS-S1",
                    "nama_prodi": "Teknik Sipil",
                    "jenjang": "S1",
                    "fakultas": "",
                    "fakultas_id": 4,
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        let create_prodi_resp = app.clone().oneshot(create_prodi).await.unwrap();
        assert_eq!(create_prodi_resp.status(), StatusCode::CREATED);
        let prodi_json = body_json(create_prodi_resp).await;
        assert_eq!(prodi_json["fakultas_id"], 4);
        assert_eq!(prodi_json["kode_fakultas"], "D");
        assert_eq!(prodi_json["fakultas"], "TEKNIK");
    })
    .await;
}

#[tokio::test]
async fn test_impor_69_prodi_dan_pemetaan_berbasis_kode_prodi() {
    run_isolated(|app, pool| async move {
        let login_req = Request::builder()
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
        let login_resp = app.clone().oneshot(login_req).await.unwrap();
        let cookie = extract_cookies(login_resp.headers());

        // 1. Verifikasi seluruh 69 program studi dari prodi.csv sudah terimpor (bukan is_contoh)
        let resmi_cnt: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM program_studi WHERE is_contoh = FALSE",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(resmi_cnt, 69);

        let d3_cnt: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM program_studi WHERE is_contoh = FALSE AND jenjang = 'D3'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(d3_cnt, 5);

        let ganda_cnt: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM program_studi WHERE kode_prodi IN ('712035', '712176', '712043', '712205')",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(ganda_cnt, 4);

        // 2. Buat pemetaan hanya berbekal kode_prodi (tanpa mengirim program_studi_id)
        let batch_req = Request::builder()
            .method("POST")
            .uri("/api/pemetaan/batch")
            .header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "kode_prodi": "711071",
                    "daftar": [{
                        "kode_prodi": "711071",
                        "jenis_sekolah": "SMA",
                        "kurikulum_sma": "kurtilas",
                        "jurusan_sma": "IPA",
                        "kode_mapel_1": "MAT-L",
                        "kode_mapel_2": "FIS",
                        "bobot_mapel_1": "30,00",
                        "bobot_mapel_2": "10,00",
                        "bobot_prestasi": "10,00",
                        "status": "aktif",
                        "catatan": "Referensi kode_prodi"
                    }]
                })
                .to_string(),
            ))
            .unwrap();
        let batch_resp = app.clone().oneshot(batch_req).await.unwrap();
        assert_eq!(batch_resp.status(), StatusCode::OK);
        let batch_json = body_json(batch_resp).await;
        assert_eq!(batch_json["jumlah_ditambah"], 1);
        assert_eq!(batch_json["hasil"][0]["kode_prodi"], "711071");
        assert_eq!(batch_json["hasil"][0]["nama_prodi"], "INFORMATIKA");
        assert_eq!(batch_json["hasil"][0]["fakultas"], "TEKNIK");

        // 3. Filter GET /api/pemetaan?kode_prodi=711071
        let filter_req = Request::builder()
            .method("GET")
            .uri("/api/pemetaan?kode_prodi=711071")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap();
        let filter_resp = app.clone().oneshot(filter_req).await.unwrap();
        assert_eq!(filter_resp.status(), StatusCode::OK);
        let filter_json = body_json(filter_resp).await;
        assert_eq!(filter_json.as_array().unwrap().len(), 1);
        assert_eq!(filter_json[0]["kode_prodi"], "711071");
    })
    .await;
}

#[tokio::test]
async fn test_kewenangan_fakultas_pengelola_vs_admin() {
    run_isolated(|app, _pool| async move {
        // Login Administrator
        let login_admin = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let admin_cookie = extract_cookies(app.clone().oneshot(login_admin).await.unwrap().headers());

        // 1. Admin membuat Pengelola Fakultas Teknik (fakultas_id = 4)
        let create_pengelola_ft = Request::builder()
            .method("POST")
            .uri("/api/admin/pengguna")
            .header(header::COOKIE, &admin_cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "199202022020031004",
                    "email": "pengelola.ft@gmail.com",
                    "nama": "Pengelola Teknik",
                    "peran": "kepala_program_studi",
                    "fakultas_id": 4,
                    "kata_sandi": "Teknik#2026",
                    "pin": "224466",
                    "aktif": true
                })
                .to_string(),
            ))
            .unwrap();
        let created_u = app.clone().oneshot(create_pengelola_ft).await.unwrap();
        assert_eq!(created_u.status(), StatusCode::CREATED);
        let created_u_json = body_json(created_u).await;
        assert_eq!(created_u_json["fakultas_id"], 4);
        assert_eq!(created_u_json["nama_fakultas"], "TEKNIK");

        // 2. Admin juga membuat pemetaan untuk prodi Fakultas Kedokteran (711203, fakultas_id = 9)
        let ked_batch = Request::builder()
            .method("POST")
            .uri("/api/pemetaan/batch")
            .header(header::COOKIE, &admin_cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "kode_prodi": "711203",
                    "daftar": [{
                        "kode_prodi": "711203",
                        "jenis_sekolah": "SMA",
                        "kurikulum_sma": "kurtilas",
                        "jurusan_sma": "IPA",
                        "kode_mapel_1": "BIO",
                        "kode_mapel_2": "KIM",
                        "bobot_mapel_1": "25,00",
                        "bobot_mapel_2": "15,00",
                        "bobot_prestasi": "10,00",
                        "status": "aktif"
                    }]
                })
                .to_string(),
            ))
            .unwrap();
        let ked_resp = app.clone().oneshot(ked_batch).await.unwrap();
        assert_eq!(ked_resp.status(), StatusCode::OK);
        let ked_id = body_json(ked_resp).await["hasil"][0]["id"]
            .as_str()
            .unwrap()
            .to_string();

        // 3. Login sebagai Pengelola Teknik (fakultas_id = 4)
        let login_ft = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "199202022020031004",
                    "metode": "kata_sandi",
                    "kredensial": "Teknik#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let ft_resp = app.clone().oneshot(login_ft).await.unwrap();
        assert_eq!(ft_resp.status(), StatusCode::OK);
        let ft_cookie = extract_cookies(ft_resp.headers());
        let ft_user = body_json(ft_resp).await;
        assert_eq!(ft_user["fakultas_id"], 4);

        // Daftar prodi bagi Pengelola Teknik hanya memuat fakultas_id = 4
        let prodi_ft_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/referensi/prodi")
                    .header(header::COOKIE, &ft_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(prodi_ft_resp.status(), StatusCode::OK);
        let prodi_ft = body_json(prodi_ft_resp).await;
        let prodi_arr = prodi_ft.as_array().unwrap();
        assert!(prodi_arr.iter().any(|p| p["kode_prodi"] == "711071"));
        assert!(!prodi_arr.iter().any(|p| p["kode_prodi"] == "711203"));
        assert!(prodi_arr.iter().all(|p| p["fakultas_id"] == 4));

        // Boleh menyimpan pemetaan prodi Teknik (711071)
        let ok_ft_batch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &ft_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "daftar": [{
                                "kode_prodi": "711071",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "kurtilas",
                                "jurusan_sma": "IPA",
                                "kode_mapel_1": "MAT-L",
                                "kode_mapel_2": null,
                                "bobot_mapel_1": "35,00",
                                "bobot_mapel_2": "0,00",
                                "bobot_prestasi": "15,00",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok_ft_batch.status(), StatusCode::OK);

        // Ditolak (403) membuat/melihat/mengubah/menghapus pemetaan prodi Kedokteran (711203)
        let deny_batch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &ft_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711203",
                            "daftar": [{
                                "kode_prodi": "711203",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "km",
                                "kode_mapel_1": "BIO",
                                "kode_mapel_2": null,
                                "bobot_mapel_1": "40,00",
                                "bobot_mapel_2": "0,00",
                                "bobot_prestasi": "10,00",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(deny_batch.status(), StatusCode::FORBIDDEN);

        let deny_get = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(format!("/api/pemetaan/{ked_id}"))
                    .header(header::COOKIE, &ft_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(deny_get.status(), StatusCode::FORBIDDEN);

        let deny_del = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/api/pemetaan/{ked_id}"))
                    .header(header::COOKIE, &ft_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(deny_del.status(), StatusCode::FORBIDDEN);

        // GET /api/pemetaan oleh Pengelola Teknik tidak memunculkan pemetaan Kedokteran
        let list_ft = body_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("GET")
                        .uri("/api/pemetaan")
                        .header(header::COOKIE, &ft_cookie)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        let list_ft_arr = list_ft.as_array().unwrap();
        assert!(list_ft_arr.iter().any(|p| p["kode_prodi"] == "711071"));
        assert!(!list_ft_arr.iter().any(|p| p["kode_prodi"] == "711203"));

        // Admin tetap melihat & berwenang pada seluruh prodi di semua fakultas
        let list_admin = body_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("GET")
                        .uri("/api/pemetaan")
                        .header(header::COOKIE, &admin_cookie)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        let list_admin_arr = list_admin.as_array().unwrap();
        assert!(list_admin_arr.iter().any(|p| p["kode_prodi"] == "711071"));
        assert!(list_admin_arr.iter().any(|p| p["kode_prodi"] == "711203"));
    })
    .await;
}

#[tokio::test]
async fn test_log_riwayat_terbatas_satu_fakultas_kecuali_admin() {
    run_isolated(|app, _pool| async move {
        // Login Administrator
        let login_admin = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let admin_cookie = extract_cookies(app.clone().oneshot(login_admin).await.unwrap().headers());

        // Buat 2 pengguna Fakultas Teknik (fakultas_id = 4) dan 1 pengguna Fakultas Kedokteran (fakultas_id = 9)
        for (nip, email, nama, fid, peran_val, sandi) in [
            (
                "199401012020031001",
                "ft1@example.test",
                "Dekan Teknik 1",
                4,
                "dekan",
                "Teknik1#2026",
            ),
            (
                "199401022020031002",
                "ft2@example.test",
                "Wakil Dekan Teknik 2",
                4,
                "wakil_dekan",
                "Teknik2#2026",
            ),
            (
                "199401032020031003",
                "fk1@example.test",
                "Kajur Kedokteran 1",
                9,
                "kepala_jurusan",
                "Kedok1#2026",
            ),
        ] {
            let create_u = Request::builder()
                .method("POST")
                .uri("/api/admin/pengguna")
                .header(header::COOKIE, &admin_cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "nip": nip,
                        "email": email,
                        "nama": nama,
                        "peran": peran_val,
                        "fakultas_id": fid,
                        "kata_sandi": sandi,
                        "pin": "112233",
                        "aktif": true
                    })
                    .to_string(),
                ))
                .unwrap();
            assert_eq!(app.clone().oneshot(create_u).await.unwrap().status(), StatusCode::CREATED);
        }

        let login_as = |nip: &'static str, sandi: &'static str| {
            let app = app.clone();
            async move {
                let req = Request::builder()
                    .method("POST")
                    .uri("/api/auth/login-nip")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "nip": nip,
                            "metode": "kata_sandi",
                            "kredensial": sandi
                        })
                        .to_string(),
                    ))
                    .unwrap();
                let resp = app.oneshot(req).await.unwrap();
                assert_eq!(resp.status(), StatusCode::OK);
                extract_cookies(resp.headers())
            }
        };

        let ft1_cookie = login_as("199401012020031001", "Teknik1#2026").await;
        let ft2_cookie = login_as("199401022020031002", "Teknik2#2026").await;
        let fk1_cookie = login_as("199401032020031003", "Kedok1#2026").await;

        // Masing-masing aktor membuat pemetaan sehingga tercatat di log_perubahan
        let admin_batch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711203",
                            "daftar": [{
                                "kode_prodi": "711203",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "kurtilas",
                                "jurusan_sma": "IPA",
                                "kode_mapel_1": "BIO",
                                "kode_mapel_2": "KIM",
                                "bobot_mapel_1": "25,00",
                                "bobot_mapel_2": "15,00",
                                "bobot_prestasi": "10,00",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(admin_batch.status(), StatusCode::OK);

        let admin_ft_batch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "daftar": [{
                                "kode_prodi": "711071",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "kurtilas",
                                "jurusan_sma": "IPS",
                                "kode_mapel_1": "EKO",
                                "kode_mapel_2": null,
                                "bobot_mapel_1": "40,00",
                                "bobot_mapel_2": "0,00",
                                "bobot_prestasi": "10,00",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(admin_ft_batch.status(), StatusCode::OK);

        let ft1_batch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &ft1_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "daftar": [{
                                "kode_prodi": "711071",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "kurtilas",
                                "jurusan_sma": "IPA",
                                "kode_mapel_1": "MAT-L",
                                "kode_mapel_2": "FIS",
                                "bobot_mapel_1": "25,00",
                                "bobot_mapel_2": "15,00",
                                "bobot_prestasi": "10,00",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ft1_batch.status(), StatusCode::OK);

        let ft2_batch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &ft2_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "daftar": [{
                                "kode_prodi": "711071",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "km",
                                "kode_mapel_1": "MAT-L",
                                "kode_mapel_2": null,
                                "bobot_mapel_1": "37,50",
                                "bobot_mapel_2": "0,00",
                                "bobot_prestasi": "12,50",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ft2_batch.status(), StatusCode::OK);

        let fk1_batch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &fk1_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711203",
                            "daftar": [{
                                "kode_prodi": "711203",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "km",
                                "kode_mapel_1": "BIO",
                                "kode_mapel_2": null,
                                "bobot_mapel_1": "40,00",
                                "bobot_mapel_2": "0,00",
                                "bobot_prestasi": "10,00",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(fk1_batch.status(), StatusCode::OK);

        // 1. Pengelola Teknik 1 melihat log dari Teknik 1, Teknik 2, serta log Administrator
        //    yang menyentuh prodi Fakultas Teknik (711071), tetapi TIDAK melihat log
        //    Kedokteran 1 maupun log Administrator untuk Kedokteran (711203).
        let riwayat_ft1 = body_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("GET")
                        .uri("/api/riwayat")
                        .header(header::COOKIE, &ft1_cookie)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        let arr_ft1 = riwayat_ft1.as_array().unwrap();
        assert!(arr_ft1.iter().any(|l| l["nip_pelaku"] == "199401012020031001"));
        assert!(arr_ft1.iter().any(|l| l["nip_pelaku"] == "199401022020031002"));
        assert!(arr_ft1
            .iter()
            .any(|l| l["nip_pelaku"] == "198001012005011001" && l["data_sesudah"]["kode_prodi"] == "711071"));
        assert!(arr_ft1.iter().all(|l| l["data_sesudah"]["kode_prodi"] == "711071"));
        assert!(!arr_ft1.iter().any(|l| l["nip_pelaku"] == "199401032020031003"));
        assert!(!arr_ft1.iter().any(|l| l["data_sesudah"]["kode_prodi"] == "711203"));

        // Pencarian NIP fakultas lain atau kode_prodi fakultas lain oleh Pengelola Teknik 1 harus tetap kosong
        for q in ["199401032020031003", "711203"] {
            let riwayat_ft1_cari_fk = body_json(
                app.clone()
                    .oneshot(
                        Request::builder()
                            .method("GET")
                            .uri(format!("/api/riwayat?q={q}"))
                            .header(header::COOKIE, &ft1_cookie)
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap(),
            )
            .await;
            assert_eq!(riwayat_ft1_cari_fk.as_array().unwrap().len(), 0);
        }

        // 2. Pengelola Kedokteran 1 melihat log Kedokteran 1 serta log Administrator pada prodi Kedokteran (711203),
        //    tanpa melihat log Teknik 1, Teknik 2, maupun log Administrator untuk Teknik (711071).
        let riwayat_fk1 = body_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("GET")
                        .uri("/api/riwayat")
                        .header(header::COOKIE, &fk1_cookie)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        let arr_fk1 = riwayat_fk1.as_array().unwrap();
        assert!(arr_fk1.iter().any(|l| l["nip_pelaku"] == "199401032020031003"));
        assert!(arr_fk1
            .iter()
            .any(|l| l["nip_pelaku"] == "198001012005011001" && l["data_sesudah"]["kode_prodi"] == "711203"));
        assert!(arr_fk1.iter().all(|l| l["data_sesudah"]["kode_prodi"] == "711203"));
        assert!(!arr_fk1.iter().any(|l| l["nip_pelaku"] == "199401012020031001"));
        assert!(!arr_fk1.iter().any(|l| l["nip_pelaku"] == "199401022020031002"));

        // 3. Administrator melihat semua log dari seluruh fakultas & pengguna
        let riwayat_admin = body_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("GET")
                        .uri("/api/riwayat")
                        .header(header::COOKIE, &admin_cookie)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        let arr_admin = riwayat_admin.as_array().unwrap();
        assert!(arr_admin.iter().any(|l| l["nip_pelaku"] == "198001012005011001"));
        assert!(arr_admin.iter().any(|l| l["nip_pelaku"] == "199401012020031001"));
        assert!(arr_admin.iter().any(|l| l["nip_pelaku"] == "199401022020031002"));
        assert!(arr_admin.iter().any(|l| l["nip_pelaku"] == "199401032020031003"));
    })
    .await;
}

#[tokio::test]
async fn test_pemetaan_validator_tka_dan_predikat() {
    run_isolated(|app, _pool| async move {
        let login_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/login-nip")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "nip": "198001012005011001",
                            "metode": "kata_sandi",
                            "kredensial": "AdminContoh#2026"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(login_resp.status(), StatusCode::OK);
        let admin_cookie = extract_cookies(login_resp.headers());

        // 1. Buat pemetaan tanpa menyertakan field TKA -> nilai default nonaktif & non_prasyarat
        let create_default = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "jenis_sekolah": "SMA",
                            "kurikulum_sma": "kurtilas",
                            "jurusan_sma": "IPA",
                            "kode_mapel_1": "MAT-L",
                            "kode_mapel_2": "FIS",
                            "bobot_mapel_1": "25,00",
                            "bobot_mapel_2": "15,00",
                            "bobot_prestasi": "10,00",
                            "status": "aktif"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_default.status(), StatusCode::CREATED);
        let created_json = body_json(create_default).await;
        assert_eq!(created_json["gunakan_validator_tka"], false);
        assert_eq!(created_json["predikat_tka_mapel_1"], "non_prasyarat");
        assert_eq!(created_json["predikat_tka_mapel_2"], "non_prasyarat");

        // 2. Perbarui lewat /api/pemetaan/batch dengan Validator TKA aktif dan predikat spesifik
        let batch_on = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "daftar": [{
                                "kode_prodi": "711071",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "kurtilas",
                                "jurusan_sma": "IPA",
                                "kode_mapel_1": "MAT-L",
                                "kode_mapel_2": "FIS",
                                "gunakan_validator_tka": true,
                                "predikat_tka_mapel_1": "baik",
                                "predikat_tka_mapel_2": "istimewa",
                                "bobot_mapel_1": "25,00",
                                "bobot_mapel_2": "15,00",
                                "bobot_prestasi": "10,00",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(batch_on.status(), StatusCode::OK);
        let batch_on_json = body_json(batch_on).await;
        assert_eq!(batch_on_json["jumlah_diperbarui"], 1);
        assert_eq!(batch_on_json["hasil"][0]["gunakan_validator_tka"], true);
        assert_eq!(batch_on_json["hasil"][0]["predikat_tka_mapel_1"], "baik");
        assert_eq!(batch_on_json["hasil"][0]["predikat_tka_mapel_2"], "istimewa");

        let pemetaan_id = batch_on_json["hasil"][0]["id"].as_str().unwrap().to_string();

        // Pastikan jejak audit mencatat perubahan Validator TKA
        let riwayat_resp = body_json(
            app.clone()
                .oneshot(
                    Request::builder()
                        .method("GET")
                        .uri(format!("/api/riwayat?q={pemetaan_id}"))
                        .header(header::COOKIE, &admin_cookie)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        let latest_log = &riwayat_resp.as_array().unwrap()[0];
        let perubahan = latest_log["daftar_perubahan"].as_array().unwrap();
        assert!(perubahan.iter().any(|p| p["kolom"] == "gunakan_validator_tka"));
        assert!(perubahan.iter().any(|p| p["kolom"] == "predikat_tka_mapel_1"));
        assert!(perubahan.iter().any(|p| p["kolom"] == "predikat_tka_mapel_2"));

        // 3. Matikan kembali Validator TKA -> predikat otomatis ternormalisasi ke non_prasyarat
        let batch_off = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "daftar": [{
                                "kode_prodi": "711071",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "kurtilas",
                                "jurusan_sma": "IPA",
                                "kode_mapel_1": "MAT-L",
                                "kode_mapel_2": "FIS",
                                "gunakan_validator_tka": false,
                                "predikat_tka_mapel_1": "baik",
                                "predikat_tka_mapel_2": "istimewa",
                                "bobot_mapel_1": "25,00",
                                "bobot_mapel_2": "15,00",
                                "bobot_prestasi": "10,00",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(batch_off.status(), StatusCode::OK);
        let batch_off_json = body_json(batch_off).await;
        assert_eq!(batch_off_json["hasil"][0]["gunakan_validator_tka"], false);
        assert_eq!(batch_off_json["hasil"][0]["predikat_tka_mapel_1"], "non_prasyarat");
        assert_eq!(batch_off_json["hasil"][0]["predikat_tka_mapel_2"], "non_prasyarat");
    })
    .await;
}

#[tokio::test]
async fn test_peran_fakultas_detail_dan_nama_dekan_pada_referensi_fakultas() {
    run_isolated(|app, _pool| async move {
        let login_admin = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let admin_cookie = extract_cookies(app.clone().oneshot(login_admin).await.unwrap().headers());

        // Buat pengguna untuk kelima peran tingkat fakultas
        let peran_list = [
            ("197501012000011001", "dekan.ft@example.test", "Prof. Dr. Ir. Ahmad Dekan", "dekan", 4),
            ("197601012001011002", "wadek.ft@example.test", "Dr. Sari Wakil Dekan", "wakil_dekan", 4),
            ("197701012002011003", "kajur.ft@example.test", "Dr. Budi Kepala Jurusan", "kepala_jurusan", 4),
            ("197801012003011004", "kaprodi.ft@example.test", "Rina, M.T. Kaprodi", "kepala_program_studi", 4),
            ("198901012015011005", "staff.ft@example.test", "Andi Staff Fakultas", "staff", 4),
        ];

        for (nip, email, nama, peran_str, fid) in peran_list {
            let create_resp = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/admin/pengguna")
                        .header(header::COOKIE, &admin_cookie)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(
                            json!({
                                "nip": nip,
                                "email": email,
                                "nama": nama,
                                "peran": peran_str,
                                "fakultas_id": fid,
                                "kata_sandi": "Fakultas#2026",
                                "pin": "112233",
                                "aktif": true
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(create_resp.status(), StatusCode::CREATED);
            let body = body_json(create_resp).await;
            assert_eq!(body["peran"], peran_str);
            assert_eq!(body["fakultas_id"], fid);
        }

        // Login sebagai Staff Fakultas -> ditolak (403) pada endpoint admin,
        // namun /api/referensi/fakultas mengembalikan nama_dekan & nip_dekan Fakultas TEKNIK.
        let staff_login = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/login-nip")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "nip": "198901012015011005",
                            "metode": "kata_sandi",
                            "kredensial": "Fakultas#2026"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(staff_login.status(), StatusCode::OK);
        let staff_cookie = extract_cookies(staff_login.headers());

        let deny_admin = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/admin/pengguna")
                    .header(header::COOKIE, &staff_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(deny_admin.status(), StatusCode::FORBIDDEN);

        let fak_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/referensi/fakultas")
                    .header(header::COOKIE, &staff_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(fak_resp.status(), StatusCode::OK);
        let faks = body_json(fak_resp).await;
        let teknik = faks
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["fakultas_id"] == 4)
            .unwrap();
        assert_eq!(teknik["nama_dekan"], "Prof. Dr. Ir. Ahmad Dekan");
        assert_eq!(teknik["nip_dekan"], "197501012000011001");
        let hukum = faks
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["fakultas_id"] == 1)
            .unwrap();
        assert!(hukum["nama_dekan"].is_null());
    })
    .await;
}

#[tokio::test]
async fn test_security_fail_closed_fakultas_dan_validasi_kelompok_mapel() {
    run_isolated(|app, pool| async move {
        let login_admin = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let admin_cookie = extract_cookies(app.clone().oneshot(login_admin).await.unwrap().headers());

        // 1. Admin membuat staff dengan fakultas_id: null -> 422 Unprocessable Entity
        let staff_no_fak = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/admin/pengguna")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "nip": "199801012024011001",
                            "email": null,
                            "nama": "Staff Tanpa Fakultas",
                            "peran": "staff",
                            "fakultas_id": null,
                            "kata_sandi": "StaffFail#2026",
                            "pin": null,
                            "aktif": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(staff_no_fak.status(), StatusCode::UNPROCESSABLE_ENTITY);

        // 2. Simulasikan akun non-admin legacy tanpa fakultas_id -> fail-closed pada semua endpoint baca & tulis
        sqlx::query("UPDATE pengguna SET fakultas_id = NULL WHERE nip = '199005152018032002'")
            .execute(&pool)
            .await
            .unwrap();

        let staff_login = app
            .clone()
            .oneshot(
                Request::builder()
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
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(staff_login.status(), StatusCode::OK);
        let staff_cookie = extract_cookies(staff_login.headers());

        for uri in ["/api/pemetaan", "/api/referensi/prodi", "/api/riwayat"] {
            let resp = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("GET")
                        .uri(uri)
                        .header(header::COOKIE, &staff_cookie)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            let data = body_json(resp).await;
            assert_eq!(data.as_array().unwrap().len(), 0);
        }

        let forbidden_post = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &staff_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "jenis_sekolah": "SMA",
                            "kurikulum_sma": "kurtilas",
                            "jurusan_sma": "IPA",
                            "kode_mapel_1": "MAT-L",
                            "kode_mapel_2": null,
                            "bobot_mapel_1": "40,00",
                            "bobot_mapel_2": "0,00",
                            "bobot_prestasi": "10,00",
                            "status": "aktif"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(forbidden_post.status(), StatusCode::FORBIDDEN);

        // 3. Validasi backend kelompok mapel sesuai jalur
        let invalid_ipa = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "jenis_sekolah": "SMA",
                            "kurikulum_sma": "kurtilas",
                            "jurusan_sma": "IPA",
                            "kode_mapel_1": "EKO",
                            "kode_mapel_2": null,
                            "bobot_mapel_1": "40,00",
                            "bobot_mapel_2": "0,00",
                            "bobot_prestasi": "10,00",
                            "status": "aktif"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(invalid_ipa.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let invalid_ips_batch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "daftar": [{
                                "kode_prodi": "711071",
                                "jenis_sekolah": "SMA",
                                "kurikulum_sma": "kurtilas",
                                "jurusan_sma": "IPS",
                                "kode_mapel_1": "FIS",
                                "kode_mapel_2": null,
                                "bobot_mapel_1": "40,00",
                                "bobot_mapel_2": "0,00",
                                "bobot_prestasi": "10,00",
                                "status": "aktif"
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(invalid_ips_batch.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let valid_ipa = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "jenis_sekolah": "SMA",
                            "kurikulum_sma": "kurtilas",
                            "jurusan_sma": "IPA",
                            "kode_mapel_1": "MAT-L",
                            "kode_mapel_2": null,
                            "bobot_mapel_1": "40,00",
                            "bobot_mapel_2": "0,00",
                            "bobot_prestasi": "10,00",
                            "status": "aktif"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(valid_ipa.status(), StatusCode::CREATED);

        // 4. Jalur SMK: mapel kelompok AGAMA tidak dapat dipilih -> 422
        sqlx::query(
            "INSERT INTO mata_pelajaran (kode_mapel, nama_mapel, kelompok, status_tka, aktif, is_contoh)
             VALUES ('PAI-SMK', 'Pendidikan Agama Islam', 'AGAMA', 'bukan_mapel_tka', TRUE, FALSE)
             ON CONFLICT (kode_mapel) DO NOTHING",
        )
        .execute(&pool)
        .await
        .unwrap();

        let smk_agama = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "jenis_sekolah": "SMK",
                            "kurikulum_sma": null,
                            "jurusan_sma": null,
                            "jurusan_smk": "Teknik Otomotif",
                            "kode_mapel_1": "PAI-SMK",
                            "kode_mapel_2": null,
                            "bobot_mapel_1": "40,00",
                            "bobot_mapel_2": "0,00",
                            "bobot_prestasi": "10,00",
                            "status": "aktif"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(smk_agama.status(), StatusCode::UNPROCESSABLE_ENTITY);
    })
    .await;
}

#[tokio::test]
async fn test_security_headers_rate_limit_auth_audit_dan_batas_batch() {
    run_isolated(|app, pool| async move {
        // 1. Verifikasi security headers pada /api/health
        let health_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health_resp.status(), StatusCode::OK);
        let headers = health_resp.headers();
        assert_eq!(headers.get("x-content-type-options").unwrap(), "nosniff");
        assert_eq!(headers.get("x-frame-options").unwrap(), "DENY");
        assert_eq!(
            headers.get("referrer-policy").unwrap(),
            "strict-origin-when-cross-origin"
        );
        assert!(headers.get("permissions-policy").is_some());

        // 2. Uji audit auth: LOGIN sukses -> LOGIN_GAGAL -> LOGOUT
        let login_ok = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/login-nip")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "nip": "198001012005011001",
                            "metode": "kata_sandi",
                            "kredensial": "AdminContoh#2026"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(login_ok.status(), StatusCode::OK);
        let admin_cookie = extract_cookies(login_ok.headers());

        let login_fail = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/login-nip")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "nip": "199005152018032002",
                            "metode": "kata_sandi",
                            "kredensial": "SandiSalah#999"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(login_fail.status(), StatusCode::UNAUTHORIZED);

        // Login kedua admin untuk membaca riwayat sebelum logout, dan uji logout
        let logout_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/logout")
                    .header(header::COOKIE, &admin_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(logout_resp.status(), StatusCode::NO_CONTENT);

        for aksi in ["LOGIN", "LOGIN_GAGAL", "LOGOUT"] {
            let cnt: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM log_perubahan WHERE aksi = $1",
            )
            .bind(aksi)
            .fetch_one(&pool)
            .await
            .unwrap();
            assert!(cnt >= 1, "Log aksi {aksi} harus tercatat di log_perubahan");
        }

        // Login ulang admin untuk uji batas MAX_BATCH_PEMETAAN (200)
        let login_ok2 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/login-nip")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "nip": "198001012005011001",
                            "metode": "kata_sandi",
                            "kredensial": "AdminContoh#2026"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let admin_cookie2 = extract_cookies(login_ok2.headers());

        let daftar_201: Vec<Value> = (0..201)
            .map(|idx| {
                json!({
                    "kode_prodi": "711071",
                    "jenis_sekolah": "SMK",
                    "kurikulum_sma": null,
                    "jurusan_sma": null,
                    "jurusan_smk": format!("Jurusan Uji {idx}"),
                    "kode_mapel_1": "MAT-L",
                    "kode_mapel_2": null,
                    "bobot_mapel_1": "40,00",
                    "bobot_mapel_2": "0,00",
                    "bobot_prestasi": "10,00",
                    "status": "aktif"
                })
            })
            .collect();

        let over_batch = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/batch")
                    .header(header::COOKIE, &admin_cookie2)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "daftar": daftar_201
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(over_batch.status(), StatusCode::UNPROCESSABLE_ENTITY);

        // 3. Uji rate limit auth dengan batas ketat (max 3 per window)
        let mut rl_config = AppConfig::from_env().unwrap();
        rl_config.allow_mock_oauth = true;
        let rl_app = build_app(AppState {
            pool: pool.clone(),
            config: rl_config,
            http: reqwest::Client::new(),
            cache: backend::cache::AppCache::new(),
            auth_limiter: backend::rate_limit::AuthRateLimiter::new(
                3,
                std::time::Duration::from_secs(900),
            ),
        });

        for attempt in 1..=4 {
            let resp = rl_app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/auth/login-nip")
                        .header("x-forwarded-for", "198.51.100.77")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(
                            json!({
                                "nip": format!("19990000000000000{attempt}"),
                                "metode": "kata_sandi",
                                "kredensial": "SandiAcak#2026"
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            if attempt <= 3 {
                assert_ne!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
            } else {
                assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
                assert!(resp.headers().get(header::RETRY_AFTER).is_some());
            }
        }
    })
    .await;
}

#[tokio::test]
async fn test_referensi_jurusan_smk_dan_relasi_pemetaan_mapel() {
    run_isolated(|app, pool| async move {
        let login_admin = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "AdminContoh#2026"
                })
                .to_string(),
            ))
            .unwrap();
        let admin_cookie = extract_cookies(app.clone().oneshot(login_admin).await.unwrap().headers());

        // 1. Verifikasi 50 jurusan SMK bawaan sudah ter-seed pada /api/referensi/jurusan-smk
        let list_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/referensi/jurusan-smk")
                    .header(header::COOKIE, &admin_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list_resp.status(), StatusCode::OK);
        let list_json = body_json(list_resp).await;
        assert_eq!(list_json.as_array().unwrap().len(), 50);

        // 2. Admin menambahkan jurusan SMK baru (ID 51) + pastikan tercatat pada log_perubahan
        let create_smk = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/admin/jurusan-smk")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "jurusan_smk_id": 51,
                            "nama_jurusan": "Teknik Robotika Industri",
                            "aktif": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_smk.status(), StatusCode::CREATED);
        let log_cnt: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM log_perubahan WHERE tabel_target = 'jurusan_smk' AND record_id = '51' AND aksi = 'TAMBAH'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(log_cnt, 1);

        // 3. Buat pemetaan hanya menyertakan jurusan_smk_id: 51 -> terhubung ke tabel jurusan_smk
        let create_pm = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "jenis_sekolah": "SMK",
                            "kurikulum_sma": null,
                            "jurusan_sma": null,
                            "jurusan_smk_id": 51,
                            "jurusan_smk": null,
                            "kode_mapel_1": "MAT-L",
                            "kode_mapel_2": null,
                            "bobot_mapel_1": "40,00",
                            "bobot_mapel_2": "0,00",
                            "bobot_prestasi": "10,00",
                            "status": "aktif"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_pm.status(), StatusCode::CREATED);
        let pm_json = body_json(create_pm).await;
        let pm_id = pm_json["id"].as_str().unwrap().to_string();
        assert_eq!(pm_json["jurusan_smk_id"], 51);
        assert_eq!(pm_json["jurusan_smk"], "Teknik Robotika Industri");

        let db_fk_id: Option<i32> =
            sqlx::query_scalar("SELECT jurusan_smk_id FROM pemetaan_mapel WHERE id = $1::uuid")
                .bind(&pm_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(db_fk_id, Some(51));

        // 4. Hapus jurusan SMK 51 saat masih dirujuk pemetaan -> 409 Conflict
        let del_conflict = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri("/api/admin/jurusan-smk/51")
                    .header(header::COOKIE, &admin_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del_conflict.status(), StatusCode::CONFLICT);

        // 5. Ubah nama jurusan SMK 51 -> GET /api/pemetaan otomatis menampilkan nama terbaru
        let upd_smk = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/api/admin/jurusan-smk/51")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "jurusan_smk_id": 51,
                            "nama_jurusan": "Teknik Mekatronika Industri",
                            "aktif": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(upd_smk.status(), StatusCode::OK);

        let get_pm = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(format!("/api/pemetaan/{pm_id}"))
                    .header(header::COOKIE, &admin_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_pm.status(), StatusCode::OK);
        let get_pm_json = body_json(get_pm).await;
        assert_eq!(get_pm_json["jurusan_smk_id"], 51);
        assert_eq!(get_pm_json["jurusan_smk"], "Teknik Mekatronika Industri");

        // 6. Tolak pemetaan dengan jurusan_smk_id yang tidak ada di referensi (9999) -> 422
        let bad_fk = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "kode_prodi": "711071",
                            "jenis_sekolah": "SMK",
                            "kurikulum_sma": null,
                            "jurusan_sma": null,
                            "jurusan_smk_id": 9999,
                            "kode_mapel_1": "MAT-L",
                            "kode_mapel_2": null,
                            "bobot_mapel_1": "40,00",
                            "bobot_mapel_2": "0,00",
                            "bobot_prestasi": "10,00",
                            "status": "aktif"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_fk.status(), StatusCode::UNPROCESSABLE_ENTITY);

        // 7. Hapus pemetaan lalu hapus jurusan SMK 51 -> 204 No Content
        let del_pm = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/api/pemetaan/{pm_id}"))
                    .header(header::COOKIE, &admin_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del_pm.status(), StatusCode::NO_CONTENT);

        let del_ok = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri("/api/admin/jurusan-smk/51")
                    .header(header::COOKIE, &admin_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del_ok.status(), StatusCode::NO_CONTENT);
    })
    .await;
}

#[tokio::test]
async fn rls_aktif_pada_seluruh_tabel_dan_tidak_memblokir_backend() {
    run_isolated(|app, pool| async move {
        let tables: Vec<&str> = vec![
            "fakultas",
            "jurusan_smk",
            "log_perubahan",
            "mata_pelajaran",
            "pemetaan_mapel",
            "pengguna",
            "program_studi",
            "sesi_pengguna",
        ];

        let rows: Vec<(String, bool, bool)> = sqlx::query_as(
            "SELECT c.relname::text, c.relrowsecurity, c.relforcerowsecurity
             FROM pg_class c
             JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname = current_schema()
               AND c.relkind = 'r'
               AND c.relname = ANY($1)
             ORDER BY c.relname",
        )
        .bind(&tables)
        .fetch_all(&pool)
        .await
        .expect("Gagal membaca status RLS tabel");

        assert_eq!(rows.len(), tables.len());
        for (name, rls, force_rls) in rows {
            assert!(rls, "RLS harus aktif pada tabel {name}");
            assert!(!force_rls, "FORCE RLS tidak boleh aktif pada tabel {name}");
        }

        for role in ["anon", "authenticated"] {
            let role_exists: bool =
                sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_roles WHERE rolname = $1)")
                    .bind(role)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            if role_exists {
                for tbl in &tables {
                    let priv_exists: bool = sqlx::query_scalar(
                        "SELECT has_table_privilege($1, current_schema() || '.' || $2, 'SELECT,INSERT,UPDATE,DELETE')",
                    )
                    .bind(role)
                    .bind(tbl)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
                    assert!(
                        !priv_exists,
                        "Role {role} seharusnya tidak memiliki hak langsung pada tabel {tbl}"
                    );
                }
            }
        }

        // Pastikan operasi backend tetap berjalan normal saat RLS aktif
        let login_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/login-nip")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "nip": "198001012005011001",
                            "metode": "kata_sandi",
                            "kredensial": "AdminContoh#2026"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(login_resp.status(), StatusCode::OK);
        let admin_cookie = extract_cookies(login_resp.headers());

        let list_resp = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/pemetaan")
                    .header(header::COOKIE, &admin_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list_resp.status(), StatusCode::OK);
        let items = body_json(list_resp).await;
        assert!(items.as_array().is_some_and(|a| !a.is_empty()));
    })
    .await;
}

#[tokio::test]
async fn test_impor_pemetaan_csv_khusus_admin() {
    run_isolated(|app, _pool| async move {
        // 1. Login sebagai Staff Fakultas TEKNIK (NIP 199005152018032002)
        let staff_login = app
            .clone()
            .oneshot(
                Request::builder()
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
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(staff_login.status(), StatusCode::OK);
        let staff_cookie = extract_cookies(staff_login.headers());

        let csv_valid = "\
kode_prodi;jenis_sekolah;kurikulum_sma;jurusan_sma;jurusan_smk_id;jurusan_smk;kode_mapel_1;kode_mapel_2;bobot_mapel_1;bobot_mapel_2;bobot_prestasi;gunakan_validator_tka;predikat_tka_mapel_1;predikat_tka_mapel_2;status;catatan
711071;SMA;kurtilas;IPS;;;EKO;;40,00;0,00;10,00;false;;;aktif;Impor IPS
711203;SMA;km;;;;BIO;;40,00;0,00;10,00;false;;;aktif;Impor Kedokteran
711071;SMK;;;1;;MAT-L;FIS;30,00;10,00;10,00;true;baik;istimewa;aktif;Impor SMK
";

        // 2. Staff non-admin ditolak (403) mengakses templat & impor pemetaan
        let tpl_staff = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/pemetaan/template.csv")
                    .header(header::COOKIE, &staff_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(tpl_staff.status(), StatusCode::FORBIDDEN);

        let imp_staff = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/import")
                    .header(header::COOKIE, &staff_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({ "isi_csv": csv_valid }).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(imp_staff.status(), StatusCode::FORBIDDEN);

        // 3. Login sebagai Administrator (NIP 198001012005011001)
        let admin_login = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/login-nip")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "nip": "198001012005011001",
                            "metode": "kata_sandi",
                            "kredensial": "AdminContoh#2026"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(admin_login.status(), StatusCode::OK);
        let admin_cookie = extract_cookies(admin_login.headers());

        let tpl_admin = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/pemetaan/template.csv")
                    .header(header::COOKIE, &admin_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(tpl_admin.status(), StatusCode::OK);

        // 4. Admin berhasil mengimpor CSV multi-fakultas -> 200 OK & tercatat di log
        let resp_ok = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/pemetaan/import")
                    .header(header::COOKIE, &admin_cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({ "isi_csv": csv_valid }).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_ok.status(), StatusCode::OK);
        let ok_json = body_json(resp_ok).await;
        assert_eq!(ok_json["jumlah_diimpor"], 3);

        let log_resp = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/riwayat?tabel=pemetaan_mapel&aksi=IMPOR")
                    .header(header::COOKIE, &admin_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(log_resp.status(), StatusCode::OK);
        let logs = body_json(log_resp).await;
        assert!(logs.as_array().is_some_and(|a| !a.is_empty()));
    })
    .await;
}

#[tokio::test]
async fn test_akun_reset_sandi_pin_dan_email_google() {
    run_isolated(|app, _pool| async move {
        // Login Admin dengan PIN
        let login = Request::builder()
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
        let login_resp = app.clone().oneshot(login).await.unwrap();
        assert_eq!(login_resp.status(), StatusCode::OK);
        let cookie = extract_cookies(login_resp.headers());

        let kirim_akun = |body: Value| {
            let app = app.clone();
            let cookie = cookie.clone();
            async move {
                app.oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/auth/akun")
                        .header(header::COOKIE, &cookie)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(body.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap()
            }
        };

        // 1. Tanpa perubahan apa pun -> 422
        let r = kirim_akun(json!({ "kredensial_saat_ini": "123456" })).await;
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY);

        // 2. Kredensial saat ini salah -> 401
        let r = kirim_akun(json!({
            "kredensial_saat_ini": "pin-salah",
            "kata_sandi_baru": "Sandi#Baru2026"
        }))
        .await;
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);

        // 3. PIN valid: reset kata sandi, PIN, dan email Google -> 200
        let r = kirim_akun(json!({
            "kredensial_saat_ini": "123456",
            "email": "akun.baru@gmail.com",
            "kata_sandi_baru": "Sandi#Baru2026",
            "pin_baru": "654321"
        }))
        .await;
        assert_eq!(r.status(), StatusCode::OK);
        let data = body_json(r).await;
        assert_eq!(data["email"], "akun.baru@gmail.com");

        // 4. Login dengan kata sandi baru berhasil
        let req = Request::builder()
            .method("POST")
            .uri("/api/auth/login-nip")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "nip": "198001012005011001",
                    "metode": "kata_sandi",
                    "kredensial": "Sandi#Baru2026"
                })
                .to_string(),
            ))
            .unwrap();
        let resp_baru = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp_baru.status(), StatusCode::OK);

        // 5. Login dengan PIN lama ditolak
        let req = Request::builder()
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
        let resp_lama = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp_lama.status(), StatusCode::UNAUTHORIZED);
    })
    .await;
}
