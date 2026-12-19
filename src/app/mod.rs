mod container;
mod routes;

use std::process::ExitCode;

use crate::features::{check_config, show_config_schema};
use crate::shared::infra::config::{self, Config};
use crate::shared::infra::log;

const USAGE: &str = "Usage:
  sentinela                   run the service
  sentinela config check      check sentinela.toml and print every value with where it comes from
  sentinela config schema     print the JSON Schema of sentinela.toml";

/// Runs the service, or one of the config commands.
pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let env = config::environment();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => serve(&env),
        ["config", "check"] => check_config::run(&check_config::CheckConfig::new(), config::load(&env)),
        ["config", "schema"] => show_config_schema::run(&show_config_schema::ShowConfigSchema::new()),
        ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Loads the config, which stops the start on any mistake, then serves until Ctrl+C or SIGTERM.
fn serve(env: &config::Env) -> ExitCode {
    let loaded = match config::load(env) {
        Ok(loaded) => loaded,
        Err(error) => {
            eprintln!("Sentinela can't start: {error}");
            return ExitCode::from(2);
        }
    };
    log::init(&loaded.config.log.level);
    match (&loaded.origin, &loaded.profile) {
        (Some(origin), profile) => tracing::info!(file = %origin, profile = profile.as_deref().unwrap_or("none"), "Config read"),
        (None, _) => tracing::info!("No sentinela.toml: the defaults and the environment only"),
    }
    for warning in &loaded.warnings {
        tracing::warn!("{warning}");
    }
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("the runtime starts");
    runtime.block_on(run(loaded.config));
    ExitCode::SUCCESS
}

async fn run(config: Config) {
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.server.port)).await.expect("the port is free");
    tracing::info!(port = config.server.port, version = env!("CARGO_PKG_VERSION"), "Sentinela listens");
    axum::serve(listener, routes::router(container::Container::new())).with_graceful_shutdown(shutdown()).await.expect("the server runs");
}

/// Ctrl+C or SIGTERM, which `docker stop` sends.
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
