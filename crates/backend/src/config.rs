use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub supabase_url: String,
    pub supabase_anon_key: String,
    pub db_schema: String,
    pub app_base_url: String,
    pub session_secret: String,
    pub allow_mock_oauth: bool,
    pub is_production: bool,
    pub auth_rate_limit_max: u32,
    pub host: String,
    pub port: u16,
    pub frontend_dist_dir: String,
}

pub fn is_production_env(app_base_url: &str) -> bool {
    let vercel_prod = env::var("VERCEL_ENV")
        .ok()
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("production"));
    let app_prod = env::var("APP_ENV")
        .ok()
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("production"));
    vercel_prod || app_prod || app_base_url.starts_with("https://")
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let _ = dotenvy::dotenv();

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| anyhow::anyhow!("Variabel lingkungan DATABASE_URL wajib diisi di .env"))?;
        let supabase_url = env::var("SUPABASE_URL")
            .unwrap_or_else(|_| "https://example.supabase.co".to_string())
            .trim_end_matches('/')
            .to_string();
        let supabase_anon_key = env::var("SUPABASE_ANON_KEY").unwrap_or_default();
        let db_schema = env::var("SUPABASE_DB_SCHEMA").unwrap_or_else(|_| "public".to_string());
        validasi_nama_skema(&db_schema)?;

        let app_base_url = env::var("APP_BASE_URL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .or_else(|| {
                env::var("VERCEL_PROJECT_PRODUCTION_URL")
                    .ok()
                    .or_else(|| env::var("VERCEL_URL").ok())
                    .map(|v| v.trim().to_string())
                    .filter(|v| !v.is_empty())
                    .map(|v| {
                        if v.starts_with("http://") || v.starts_with("https://") {
                            v
                        } else {
                            format!("https://{v}")
                        }
                    })
            })
            .unwrap_or_else(|| "http://127.0.0.1:8080".to_string())
            .trim_end_matches('/')
            .to_string();
        let is_production = is_production_env(&app_base_url);
        let session_secret = match env::var("SESSION_SECRET") {
            Ok(val) if val.trim().len() >= 32 => val.trim().to_string(),
            _ if is_production => {
                anyhow::bail!(
                    "SESSION_SECRET wajib diset minimal 32 karakter pada lingkungan produksi."
                );
            }
            _ => {
                let mut bytes = [0u8; 32];
                rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut bytes);
                tracing::warn!(
                    "SESSION_SECRET tidak diset atau kurang dari 32 karakter; menggunakan kunci acak sementara untuk sesi pengembangan."
                );
                hex::encode(bytes)
            }
        };
        let requested_mock_oauth = env::var("ALLOW_MOCK_OAUTH")
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);
        let allow_mock_oauth = if is_production {
            if requested_mock_oauth {
                tracing::warn!(
                    "ALLOW_MOCK_OAUTH diabaikan dan dipaksa nonaktif pada lingkungan produksi."
                );
            }
            false
        } else {
            requested_mock_oauth
        };
        let auth_rate_limit_max = env::var("AUTH_RATE_LIMIT_MAX")
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .unwrap_or(20)
            .max(1);
        let host = env::var("HOST")
            .ok()
            .map(|h| h.trim().to_string())
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| "127.0.0.1".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(8080);
        let frontend_dist_dir = env::var("FRONTEND_DIST_DIR")
            .unwrap_or_else(|_| "crates/frontend/dist".to_string());

        Ok(Self {
            database_url,
            supabase_url,
            supabase_anon_key,
            db_schema,
            app_base_url,
            session_secret,
            allow_mock_oauth,
            is_production,
            auth_rate_limit_max,
            host,
            port,
            frontend_dist_dir,
        })
    }
}

pub fn validasi_nama_skema(schema: &str) -> anyhow::Result<()> {
    if schema.is_empty()
        || !schema
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        anyhow::bail!("Nama skema SUPABASE_DB_SCHEMA tidak valid: {schema}");
    }
    Ok(())
}
