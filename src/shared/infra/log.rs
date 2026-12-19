use std::io::IsTerminal;

use tracing_subscriber::EnvFilter;

/// Logs to stdout at `level` (`log.level` of the config) unless `RUST_LOG` says otherwise. Colors only on a
/// terminal, so Docker logs stay plain text.
pub fn init(level: &str) {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(level)))
        .with_ansi(std::io::stdout().is_terminal())
        .init();
}
