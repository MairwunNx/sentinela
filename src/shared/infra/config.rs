use std::env;

pub struct Config {
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Self {
        Self { port: env::var("SENTINELA_PORT").ok().and_then(|port| port.parse().ok()).unwrap_or(8080) }
    }
}
