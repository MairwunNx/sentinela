use serde_json::Value;

use crate::entities::camera::Camera;
use crate::shared::infra::config::{Loaded, Source};
use crate::shared::lib::secret::Secret;

/// Shows what Sentinela would run with: every value and where it comes from, secrets masked.
pub struct CheckConfig;

/// One line of the report.
pub struct Row {
    pub path: String,
    pub value: String,
    pub source: String,
}

/// A camera and its streams, the password masked.
pub struct CameraRow {
    pub name: String,
    pub enabled: bool,
    pub ptz: bool,
    pub zones: Vec<String>,
    pub main: String,
    pub sub: Option<String>,
}

pub struct Report {
    pub origin: Option<String>,
    pub profile: Option<String>,
    pub rows: Vec<Row>,
    pub cameras: Vec<CameraRow>,
    pub warnings: Vec<String>,
}

impl CheckConfig {
    pub fn new() -> Self {
        Self
    }

    pub fn run(&self, loaded: &Loaded) -> Report {
        let rows = loaded
            .settings
            .iter()
            .map(|setting| {
                let value = match (&setting.value, setting.secret) {
                    (Value::Null, _) => "unset".to_owned(),
                    (Value::String(text), true) => Secret::masked(text),
                    (Value::String(text), false) => mask_url(text),
                    (other, _) => other.to_string(),
                };
                let source = match &setting.source {
                    Source::Default => "default".to_owned(),
                    Source::File => "file".to_owned(),
                    Source::Env(name) => format!("environment {name}"),
                };
                Row { path: setting.path.clone(), value, source }
            })
            .collect();
        let cameras = loaded
            .config
            .cameras
            .iter()
            .map(|config| {
                let camera = Camera::from_config(config, &loaded.config.camera_account);
                CameraRow {
                    name: camera.name,
                    enabled: camera.enabled,
                    ptz: camera.ptz,
                    zones: camera.zones,
                    main: mask_url(camera.main.expose()),
                    sub: camera.sub.as_ref().map(|sub| mask_url(sub.expose())),
                }
            })
            .collect();
        Report { origin: loaded.origin.clone(), profile: loaded.profile.clone(), rows, cameras, warnings: loaded.warnings.clone() }
    }
}

/// `rtsp://user:secret@host/x` becomes `rtsp://user:…@host/x`: a URL in the file may carry a password.
fn mask_url(text: &str) -> String {
    let Some((scheme, rest)) = text.split_once("://") else { return text.to_owned() };
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let Some(at) = rest[..authority_end].rfind('@') else { return text.to_owned() };
    match rest[..at].split_once(':') {
        Some((user, _)) => format!("{scheme}://{user}:…{}", &rest[at..]),
        None => text.to_owned(),
    }
}
