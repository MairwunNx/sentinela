use std::process::ExitCode;

use super::action::ShowConfigSchema;

/// `sentinela config schema`: prints the schema to stdout.
pub fn run(show_config_schema: &ShowConfigSchema) -> ExitCode {
    println!("{}", show_config_schema.run());
    ExitCode::SUCCESS
}
