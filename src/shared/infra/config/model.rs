//! What `sentinela.toml` holds. Each field's doc comment becomes its description in the JSON Schema.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::lib::secret::Secret;

/// Sentinela's settings: the code's defaults, then `sentinela.toml`, then the environment.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
#[schemars(title = "sentinela.toml")]
pub struct Config {
    pub server: Server,
    pub metrics: Metrics,
    pub log: Log,
    pub storage: Storage,
    pub arming: Arming,
    pub recording: Recording,
    pub camera_account: CameraAccount,
    /// Your cameras, as many as you have. A camera that is off or unreachable never holds back the others.
    pub cameras: Vec<CameraConfig>,
    pub telegram: Telegram,
}

/// The HTTP server: the API and the web app.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Server {
    /// The port to listen on. `SENTINELA_PORT` sets it too.
    #[schemars(range(min = 1))]
    pub port: u16,
}

impl Default for Server {
    fn default() -> Self {
        Self { port: 8080 }
    }
}

/// Metrics for Prometheus, on a port of their own that no proxy publishes: they show the guard's mode.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Metrics {
    /// The port of `GET /metrics`. 0 turns the metrics off.
    pub port: u16,
}

impl Default for Metrics {
    fn default() -> Self {
        Self { port: 9464 }
    }
}

/// The log on stdout.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Log {
    /// trace, debug, info, warn, or error, or a filter such as `info,sentinela=debug`. `RUST_LOG` wins over it.
    pub level: String,
}

impl Default for Log {
    fn default() -> Self {
        Self { level: "info".into() }
    }
}

/// Where Sentinela keeps its data.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Storage {
    /// The folder for the database and the recordings. The image sets it to `/data`.
    pub data_dir: String,
}

impl Default for Storage {
    fn default() -> Self {
        Self { data_dir: "data".into() }
    }
}

/// Arming: the delays before the guard starts and before an entry raises the alarm.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Arming {
    /// Seconds between “arm” and the guard, so you can leave.
    #[schemars(range(max = 600))]
    pub exit_delay_seconds: u32,
    /// Seconds between motion in an entry zone and the alarm, so you can disarm when you come home.
    #[schemars(range(max = 300))]
    pub entry_delay_seconds: u32,
    /// The zones where the entry delay applies, such as the hallway by the front door. Elsewhere the alarm is instant.
    pub entry_zones: Vec<String>,
}

impl Default for Arming {
    fn default() -> Self {
        Self { exit_delay_seconds: 60, entry_delay_seconds: 30, entry_zones: vec!["entry".into()] }
    }
}

/// Recording while armed.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Recording {
    /// The disk Sentinela may fill with recordings, in gigabytes. The oldest segments no incident holds go first.
    #[schemars(range(min = 1, max = 100000))]
    pub budget_gb: f64,
    /// Minutes of the main stream kept in the ring buffer.
    #[schemars(range(min = 1, max = 240))]
    pub buffer_minutes: u32,
    /// Days an incident's recordings stay.
    #[schemars(range(min = 1, max = 3650))]
    pub incident_retention_days: u32,
}

impl Default for Recording {
    fn default() -> Self {
        Self { budget_gb: 25.0, buffer_minutes: 15, incident_retention_days: 90 }
    }
}

/// The local account of your cameras, which every camera uses unless it names its own.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct CameraAccount {
    /// The user name. `CAMERA_USER` sets it too.
    pub user: Option<String>,
    /// The password. Keep it in `CAMERA_PASSWORD` rather than in the file.
    pub password: Option<Secret>,
}

/// How Sentinela builds a camera's stream addresses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CameraProfile {
    /// TP-Link Tapo: `rtsp://<address>:554/stream1` is the main stream, `/stream2` the substream.
    #[default]
    Tapo,
    /// Any RTSP camera: give the full `url`, and `sub_url` if it has a substream.
    Generic,
}

/// One camera.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CameraConfig {
    /// Lower-case letters, digits, and hyphens, such as `hallway`. Alerts and the archive use it.
    pub name: String,
    /// Off keeps the camera in the file without pulling its stream.
    #[serde(default = "yes")]
    pub enabled: bool,
    /// tapo builds the stream paths from `address`, generic takes `url`.
    #[serde(default)]
    pub profile: CameraProfile,
    /// The camera's host or IP address, with a port if it isn't 554. Give it or `url`, not both.
    #[serde(default)]
    pub address: Option<String>,
    /// The full RTSP URL of the main stream, for a camera without a profile.
    #[serde(default)]
    pub url: Option<String>,
    /// The full RTSP URL of the substream, if the camera has one.
    #[serde(default)]
    pub sub_url: Option<String>,
    /// The zones the camera watches, such as `entry`.
    #[serde(default)]
    pub zones: Vec<String>,
    /// This camera's own user name, if it differs from `[camera_account]`.
    #[serde(default)]
    pub user: Option<String>,
    /// This camera's own password, if it differs from `[camera_account]`.
    #[serde(default)]
    pub password: Option<Secret>,
}

fn yes() -> bool {
    true
}

/// The Telegram bot that alerts you and takes your commands.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Telegram {
    /// The bot's token from @BotFather. Keep it in `TELEGRAM_BOT_TOKEN` rather than in the file.
    pub bot_token: Option<Secret>,
    /// Who gets the alerts and may talk to the bot: you, your partner, a neighbour.
    pub users: Vec<TelegramUser>,
}

/// One person the bot serves. Give `id` or `username`: the bot learns the ID of a username at its first /start.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TelegramUser {
    /// The numeric Telegram user ID.
    #[serde(default)]
    pub id: Option<i64>,
    /// The Telegram username, with or without the @: 5–32 letters, digits, and underscores.
    #[serde(default)]
    pub username: Option<String>,
    /// admin arms, disarms, and watches; viewer only watches and gets the alerts.
    #[serde(default)]
    pub role: TelegramRole,
}

/// What a Telegram user may do.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TelegramRole {
    /// Arms, disarms, pauses, and watches.
    #[default]
    Admin,
    /// Gets the alerts and watches, changes nothing.
    Viewer,
}
