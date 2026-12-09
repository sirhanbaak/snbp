use backend::cache::AppCache;
use backend::config::AppConfig;
use backend::db::{buat_pool, jalankan_migrasi, seed_data_contoh};
use backend::{build_app, AppState};
use std::env;
use std::net::{IpAddr, SocketAddr};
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

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = AppConfig::from_env()?;
    let args: Vec<String> = env::args().collect();
    let run_migrate = args.iter().any(|a| a == "--migrate");
    let run_seed = args.iter().any(|a| a == "--seed-contoh");
    let only_cli = args.iter().any(|a| a == "--only-cli");

    let pool = buat_pool(&config.database_url, &config.db_schema).await?;

    if run_migrate {
        jalankan_migrasi(&pool, &config.db_schema).await?;
        tracing::info!("Migrasi skema '{}' berhasil dijalankan.", config.db_schema);
    }

    if run_seed {
        seed_data_contoh(&pool).await?;
        tracing::info!("Data contoh (is_contoh = TRUE) berhasil disiapkan.");
    }

    if only_cli || (run_migrate && !args.iter().any(|a| a == "--serve")) || (run_seed && !args.iter().any(|a| a == "--serve")) {
        if !args.iter().any(|a| a == "--serve") {
            return Ok(());
        }
    }

    let state = AppState {
        pool,
        config: config.clone(),
        http: backend::buat_http_client(),
        cache: AppCache::new(),
    };
    let app = build_app(state);
    let ip: IpAddr = config
        .host
        .parse()
        .unwrap_or(IpAddr::from([127, 0, 0, 1]));
    let addr = SocketAddr::new(ip, config.port);
    tracing::info!("Server backend SNBP berjalan di http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}
