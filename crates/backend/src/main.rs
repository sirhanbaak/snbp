use backend::cache::AppCache;
use backend::config::AppConfig;
use backend::db::{buat_pool, jalankan_migrasi, seed_data_contoh};
use backend::rate_limit::AuthRateLimiter;
use backend::{build_app, AppState};
use std::env;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tracing_subscriber::EnvFilter;

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sigterm) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sigterm.recv().await;
        } else {
            std::future::pending::<()>().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("Menerima sinyal henti, menutup server secara anggun...");
}

async fn run_healthcheck() -> anyhow::Result<()> {
    let port = env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(8080);
    let url = format!("http://127.0.0.1:{port}/api/health");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let resp = client.get(&url).send().await?;
    if !resp.status().is_success() {
        anyhow::bail!("Healthcheck gagal dengan status {}", resp.status());
    }
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--healthcheck") {
        return run_healthcheck().await;
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = AppConfig::from_env()?;
    let run_migrate = args.iter().any(|a| a == "--migrate");
    let run_seed = args.iter().any(|a| a == "--seed-contoh");
    let only_cli = args.iter().any(|a| a == "--only-cli");
    let run_serve = args.iter().any(|a| a == "--serve");

    let pool = buat_pool(&config.database_url, &config.db_schema).await?;

    if run_migrate {
        jalankan_migrasi(&pool, &config.db_schema).await?;
        tracing::info!("Migrasi skema '{}' berhasil dijalankan.", config.db_schema);
    }

    if run_seed {
        seed_data_contoh(&pool).await?;
        tracing::info!("Data contoh (is_contoh = TRUE) berhasil disiapkan.");
    }

    if !run_serve && (only_cli || run_migrate || run_seed) {
        return Ok(());
    }

    let state = AppState {
        pool,
        config: config.clone(),
        http: backend::buat_http_client(),
        cache: AppCache::new(),
        auth_limiter: AuthRateLimiter::new(config.auth_rate_limit_max, Duration::from_secs(900)),
    };
    let app = build_app(state);
    let ip: IpAddr = config
        .host
        .parse()
        .unwrap_or(IpAddr::from([127, 0, 0, 1]));
    let addr = SocketAddr::new(ip, config.port);
    tracing::info!("Server backend SNBP berjalan di http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}
