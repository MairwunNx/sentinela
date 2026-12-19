use std::process::ExitCode;

use super::action::CheckConfig;
use crate::shared::infra::config::{ConfigError, Loaded};

/// `sentinela config check`: prints the report, or the error that would stop the start.
pub fn run(check_config: &CheckConfig, loaded: Result<Loaded, ConfigError>) -> ExitCode {
    let loaded = match loaded {
        Ok(loaded) => loaded,
        Err(error) => {
            println!("✗ {error}");
            return ExitCode::FAILURE;
        }
    };
    let report = check_config.run(&loaded);
    match (&report.origin, &report.profile) {
        (Some(origin), Some(profile)) => println!("✓ {origin}, profile {profile}"),
        (Some(origin), None) => println!("✓ {origin}"),
        (None, _) => println!("✓ No sentinela.toml: the defaults and the environment only"),
    }
    println!();
    let width = report.rows.iter().map(|row| row.path.len()).max().unwrap_or(0);
    let value_width = report.rows.iter().map(|row| row.value.chars().count()).max().unwrap_or(0).min(48);
    for row in &report.rows {
        println!("{:width$}  {:value_width$}  ({})", row.path, row.value, row.source);
    }
    if !report.cameras.is_empty() {
        println!("\nCameras:");
        for camera in &report.cameras {
            let state = if camera.enabled { "on " } else { "off" };
            let zones = if camera.zones.is_empty() { "no zones".to_owned() } else { format!("zones {}", camera.zones.join(", ")) };
            let turns = if camera.ptz { ", turns" } else { "" };
            println!("  {} {state}  {zones}{turns}", camera.name);
            println!("    main {}", camera.main);
            if let Some(sub) = &camera.sub {
                println!("    sub  {sub}");
            }
        }
    }
    for warning in &report.warnings {
        println!("\n! {warning}");
    }
    ExitCode::SUCCESS
}
