use crate::shared::infra::config;

/// The JSON Schema of `sentinela.toml`, for an editor: the file's `#:schema` line points at it.
pub struct ShowConfigSchema;

impl ShowConfigSchema {
    pub fn new() -> Self {
        Self
    }

    pub fn run(&self) -> String {
        serde_json::to_string_pretty(&config::schema()).expect("the schema serializes")
    }
}
