mod container;
mod routes;

use crate::shared::infra::{config::Config, log};

/// Starts the server and stops it cleanly on Ctrl+C or SIGTERM, which `docker stop` sends.
pub async fn run() {
    log::init();
    let config = Config::from_env();
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port)).await.expect("the port is free");
    tracing::info!(port = config.port, version = env!("CARGO_PKG_VERSION"), "Sentinela listens");
    axum::serve(listener, routes::router(container::Container::new())).with_graceful_shutdown(shutdown()).await.expect("the server runs");
}

async fn shutdown() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.expect("Ctrl+C can be caught") };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("SIGTERM can be caught").recv().await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("Sentinela stops");
}
