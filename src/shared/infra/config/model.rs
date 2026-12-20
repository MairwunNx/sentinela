//! What `sentinela.toml` holds. Each field's doc comment becomes its description in the JSON Schema.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::shared::infra::notify::{Language, Severity};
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
    pub database: Database,
    pub arming: Arming,
    pub alarm: Alarm,
    pub incidents: Incidents,
    pub recording: Recording,
    pub detection: Detection,
    pub people: People,
    pub link: Link,
    pub camera_account: CameraAccount,
    /// Your cameras, as many as you have. A camera that is off or unreachable never holds back the others.
    pub cameras: Vec<CameraConfig>,
    pub telegram: Telegram,
    pub notify: Notify,
    pub web: Web,
    pub go2rtc: Go2rtc,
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

/// Where Sentinela keeps its data: the database on the server, the video in an S3-compatible bucket such as
/// Cloudflare R2. The server's disk holds only the queue of segments waiting for the upload.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Storage {
    /// The folder for the database and the upload queue. The image sets it to `/data`.
    pub data_dir: String,
    /// The bucket's S3 endpoint, such as `https://<account>.r2.cloudflarestorage.com`.
    pub endpoint: Option<String>,
    /// The bucket for the recordings.
    pub bucket: Option<String>,
    /// The bucket's region: `auto` for R2.
    pub region: String,
    /// The access key's ID. `AWS_ACCESS_KEY_ID` sets it too.
    pub access_key_id: Option<Secret>,
    /// The access key's secret. Keep it in `AWS_SECRET_ACCESS_KEY` rather than in the file.
    pub secret_access_key: Option<Secret>,
    /// The space recordings may take in the bucket, in gigabytes. The oldest segments no incident holds go first.
    #[schemars(range(min = 1, max = 100000))]
    pub budget_gb: f64,
    /// Days an incident's recordings and stills stay in the bucket after it closes.
    #[schemars(range(min = 1, max = 3650))]
    pub incident_retention_days: u32,
    /// The server's disk the upload queue may take while the bucket is out of reach, in gigabytes. Past it, the
    /// oldest segments no incident holds go first.
    #[schemars(range(min = 0.1, max = 1000))]
    pub upload_queue_gb: f64,
}

impl Default for Storage {
    fn default() -> Self {
        Self {
            data_dir: "data".into(),
            endpoint: None,
            bucket: None,
            region: "auto".into(),
            access_key_id: None,
            secret_access_key: None,
            budget_gb: 30.0,
            incident_retention_days: 90,
            upload_queue_gb: 5.0,
        }
    }
}

/// The database of modes, the journal, events, and incidents. SQLite in `storage.data_dir` by default, PostgreSQL or
/// MySQL for a database you already run.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Database {
    /// `sqlite://data/sentinela.db`, `postgres://user@host:5432/name`, or `mysql://user@host:3306/name`. Empty
    /// means `sentinela.db` in `storage.data_dir`. `DATABASE_URL` sets it too. Keep the password out of it.
    pub url: Option<String>,
    /// The password of PostgreSQL or MySQL. Keep it in `DATABASE_PASSWORD` rather than in the file.
    pub password: Option<Secret>,
    /// Hours between snapshots of a SQLite database to the bucket of `[storage]`, under `snapshots/`. 0 turns
    /// them off. PostgreSQL and MySQL keep their own backups.
    #[schemars(range(min = 0, max = 720))]
    pub snapshot_hours: f64,
    /// How many snapshots the bucket keeps. Older ones go.
    #[schemars(range(min = 1, max = 1000))]
    pub snapshot_keep: u32,
}

impl Default for Database {
    fn default() -> Self {
        Self { url: None, password: None, snapshot_hours: 6.0, snapshot_keep: 28 }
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

/// How events link into incidents, and the rules of sound.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Incidents {
    /// Seconds after an incident's latest event that a new event still joins it: a person who walks past both cameras
    /// is one incident, one message.
    #[schemars(range(min = 10, max = 600))]
    pub window_seconds: u32,
    /// Seconds after a sound in which motion or a person on any camera turns it into an intrusion. Without them the
    /// sound alone is a warning with a clip.
    #[schemars(range(min = 5, max = 300))]
    pub sound_follow_seconds: u32,
    /// Seconds of the clip that comes with a sound alone, half before the sound and half after.
    #[schemars(range(min = 4, max = 60))]
    pub sound_clip_seconds: u32,
    /// Seconds of each camera's clip after the alarm or the entry delay began, 5 of them before it.
    #[schemars(range(min = 10, max = 120))]
    pub alarm_clip_seconds: u32,
}

impl Default for Incidents {
    fn default() -> Self {
        Self { window_seconds: 60, sound_follow_seconds: 30, sound_clip_seconds: 10, alarm_clip_seconds: 20 }
    }
}

/// What raises the alarm while the home is guarded.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Alarm {
    /// The kinds of event that raise the alarm, or the entry delay in an entry zone. The bot and the web app can
    /// change the set while Sentinela runs; this is the set until they do. Other events are only kept.
    pub triggers: Vec<AlarmTrigger>,
}

impl Default for Alarm {
    fn default() -> Self {
        Self { triggers: vec![AlarmTrigger::Person, AlarmTrigger::Contact] }
    }
}

/// An event that can raise the alarm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum AlarmTrigger {
    /// Motion in a camera's picture: sensitive to light and pets.
    Motion,
    /// A person a camera recognised.
    Person,
    /// A loud sound.
    Sound,
    /// A door or window sensor opened.
    Contact,
}

/// Recording while armed.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Recording {
    /// Minutes of the main stream kept in the ring buffer.
    #[schemars(range(min = 1, max = 240))]
    pub buffer_minutes: u32,
}

impl Default for Recording {
    fn default() -> Self {
        Self { buffer_minutes: 15 }
    }
}

/// Motion and sound detection while the home is guarded, on each enabled camera's substream through go2rtc.
/// Disarmed, nothing is decoded.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Detection {
    /// Motion detection: FFmpeg decodes the substream into small grey frames, which Sentinela compares with the
    /// background.
    pub motion: bool,
    /// Sound detection: the loudness of the substream's audio against the background.
    pub sound: bool,
    /// Frames a second the motion detector compares.
    #[schemars(range(min = 1, max = 15))]
    pub fps: u32,
    /// The width of the grey frames, in pixels.
    #[schemars(range(min = 64, max = 1280))]
    pub width: u32,
    /// The height of the grey frames, in pixels.
    #[schemars(range(min = 36, max = 720))]
    pub height: u32,
    /// How much a pixel's brightness must change, of 255, to count as changed.
    #[schemars(range(min = 5, max = 128))]
    pub pixel_threshold: u8,
    /// The least share of a zone's picture, in percent, that must change for motion.
    #[schemars(range(min = 0.01, max = 100))]
    pub min_area_percent: f64,
    /// Frames in a row the change must last, so a flicker isn't motion.
    #[schemars(range(min = 1, max = 50))]
    pub frames: u32,
    /// A change of more than this share of the picture at once, in percent, is the light or the camera's exposure,
    /// not motion: the detector takes the new picture as its background.
    #[schemars(range(min = 5, max = 100))]
    pub light_change_percent: f64,
    /// Seconds without motion events after the light changed or the camera turned, while the picture calms down.
    #[schemars(range(min = 0, max = 60))]
    pub settle_seconds: u32,
    /// Seconds between two events of the same zone, or of the same camera's sound, while it goes on.
    #[schemars(range(min = 1, max = 600))]
    pub repeat_seconds: u32,
    /// Decibels a sound must rise over the background, for a camera no calibration has set yet.
    #[schemars(range(min = 3, max = 60))]
    pub sound_threshold_db: f64,
    /// Minutes the calibration listens to the background when the request names none.
    #[schemars(range(min = 1, max = 240))]
    pub calibration_minutes: u32,
}

impl Default for Detection {
    fn default() -> Self {
        Self {
            motion: true,
            sound: true,
            fps: 5,
            width: 320,
            height: 180,
            pixel_threshold: 25,
            min_area_percent: 0.5,
            frames: 3,
            light_change_percent: 40.0,
            settle_seconds: 3,
            repeat_seconds: 10,
            sound_threshold_db: 20.0,
            calibration_minutes: 30,
        }
    }
}

/// Person detection: while the home is guarded and the motion detector sees motion, a model looks at the camera's
/// substream a few frames a second. Off with `detection.motion` off, since it waits for motion.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct People {
    pub enabled: bool,
    /// The model in ONNX: a DETR-family detector, such as D-FINE, with the input `pixel_values` and the outputs
    /// `logits` and `pred_boxes`. The image carries D-FINE-N trained on COCO.
    pub model: String,
    /// The model's labelmap: a text file with one label a line, in the order of its classes.
    pub labels: String,
    /// The label that means a person.
    pub label: String,
    /// The side of the square the model sees, in pixels: 640 finds people best, 320 runs 2.5 times faster.
    #[schemars(range(min = 160, max = 1280))]
    pub input: u32,
    /// How sure the model must be, in percent, that it sees a person.
    #[schemars(range(min = 1, max = 99))]
    pub confidence_percent: f64,
    /// Frames a second it looks at, while something moves.
    #[schemars(range(min = 1, max = 10))]
    pub fps: u32,
    /// The size of the frames it reads, in pixels: the stills with the frames around people have it too.
    #[schemars(range(min = 160, max = 2560))]
    pub width: u32,
    #[schemars(range(min = 90, max = 1440))]
    pub height: u32,
    /// A person is there when at least `hits` of the last `window` frames show one.
    #[schemars(range(min = 1, max = 30))]
    pub hits: u32,
    #[schemars(range(min = 1, max = 30))]
    pub window: u32,
    /// Seconds it keeps looking after the last motion.
    #[schemars(range(min = 1, max = 120))]
    pub watch_seconds: u32,
    /// A model for each camera, so cameras that move at once are looked at at once, each on a core of its own, for
    /// about 100 MB a camera. Off, one model serves every camera on one core, and they take turns.
    pub parallel: bool,
}

impl Default for People {
    fn default() -> Self {
        Self {
            enabled: true,
            model: "/usr/local/share/sentinela/dfine-n-coco.onnx".into(),
            labels: "/usr/local/share/sentinela/coco-labels.txt".into(),
            label: "person".into(),
            input: 640,
            confidence_percent: 50.0,
            fps: 3,
            width: 1280,
            height: 720,
            hits: 2,
            window: 4,
            watch_seconds: 10,
            parallel: true,
        }
    }
}

/// The link to your home: the cameras' streams through go2rtc (`[go2rtc]`), their RTSP port, and the router at the
/// far end of the tunnel. While the home is guarded, silence past `lost_seconds` is an event: one camera matters, every camera
/// and the router at once means no link or no power at home.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Link {
    /// Seconds between checks of every camera and the router.
    #[schemars(range(min = 2, max = 300))]
    pub check_seconds: u32,
    /// Seconds of silence before a camera or the router counts as lost.
    #[schemars(range(min = 10, max = 3600))]
    pub lost_seconds: u32,
    /// The router's IP address in the tunnel, such as `10.77.0.2`, which must answer a ping. Empty checks only
    /// the cameras.
    pub router: Option<String>,
    /// A URL Sentinela calls every `heartbeat_seconds` while it runs, such as a healthchecks.io check, which
    /// tells you when the calls stop. `HEARTBEAT_URL` sets it too.
    pub heartbeat_url: Option<Secret>,
    /// Seconds between heartbeats.
    #[schemars(range(min = 10, max = 3600))]
    pub heartbeat_seconds: u32,
}

impl Default for Link {
    fn default() -> Self {
        Self { check_seconds: 10, lost_seconds: 180, router: None, heartbeat_url: None, heartbeat_seconds: 60 }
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
    /// Whether the camera turns (pan and tilt), so the bot and the web app show the arrows. Tapo cameras do by
    /// default, others don't.
    #[serde(default)]
    pub ptz: Option<bool>,
    /// The port of the camera's ONVIF service, which turns it, on the host of `address` or `url`. Empty: 2020 for
    /// tapo, 80 for generic.
    #[serde(default)]
    pub onvif_port: Option<u16>,
    /// The zones the camera watches, such as `entry`.
    #[serde(default)]
    pub zones: Vec<String>,
    /// Parts of the picture the motion detector ignores, such as a window or a TV, each `[left, top, right,
    /// bottom]` in fractions of the picture from 0 to 1: `[0.6, 0, 1, 0.5]` is the upper right part.
    #[serde(default)]
    pub mask: Vec<[f64; 4]>,
    /// Parts of the picture that belong to one of `zones`, such as the front door to `entry`. The rest of the
    /// picture belongs to the first zone no area names.
    #[serde(default)]
    pub areas: Vec<AreaConfig>,
    /// This camera's own user name, if it differs from `[camera_account]`.
    #[serde(default)]
    pub user: Option<String>,
    /// This camera's own password, if it differs from `[camera_account]`.
    #[serde(default)]
    pub password: Option<Secret>,
}

/// A part of a camera's picture that belongs to a zone.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AreaConfig {
    /// One of the camera's `zones`.
    pub zone: String,
    /// `[left, top, right, bottom]` in fractions of the picture from 0 to 1.
    pub rect: [f64; 4],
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
    /// Who gets the alerts and may talk to the bot: you, your partner, a neighbour. The same people sign in to the
    /// web app, with the same role.
    pub users: Vec<TelegramUser>,
    /// The Client Secret of “Login Widget” in @BotFather, for the sign-in in a browser. Keep it in
    /// `TELEGRAM_LOGIN_SECRET` rather than in the file. Without it only the Mini App signs in.
    pub login_secret: Option<Secret>,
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
    /// The language of this user's alerts and answers. Empty means `notify.language`.
    #[serde(default)]
    pub language: Option<Language>,
    /// The least severe alerts this user gets: info, warning, or critical.
    #[serde(default)]
    pub min_severity: Severity,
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

/// Notifications on every channel: the language by default and the channels besides Telegram.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Notify {
    /// en, es, or ru: the language of every recipient that names none of their own.
    pub language: Language,
    /// The web app's public address, such as `https://sentinela.example.com`. A channel without buttons links its
    /// actions there.
    pub web_url: Option<String>,
    /// Webhooks: each notification is a POST of JSON to the URL.
    pub webhooks: Vec<WebhookConfig>,
}

/// One webhook.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WebhookConfig {
    /// Lower-case letters, digits, and hyphens, such as `home-assistant`. The delivery journal uses it.
    pub name: String,
    /// The http:// or https:// address the JSON goes to.
    pub url: String,
    /// Sent as `Authorization: Bearer …`. Keep it in the environment through `${…}`.
    #[serde(default)]
    pub token: Option<Secret>,
    /// The language of the texts. Empty means `notify.language`.
    #[serde(default)]
    pub language: Option<Language>,
    /// The least severe notifications it gets: info, warning, or critical.
    #[serde(default)]
    pub min_severity: Severity,
}

/// The web app and its API: the sign-in through Telegram and the sessions.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Web {
    /// The address people open, such as `https://sec.example.com`, without a path. The sign-in in a browser
    /// sends Telegram back to `<public_url>/api/auth/telegram/callback`: register both in @BotFather.
    pub public_url: Option<String>,
    /// Days a sign-in lasts.
    #[schemars(range(min = 1, max = 365))]
    pub session_days: u32,
    /// Seconds the Mini App's launch data stays good for a sign-in. Telegram signs it when the Mini App opens.
    #[schemars(range(min = 60, max = 86400))]
    pub init_data_max_age_seconds: u32,
    /// The header that carries the visitor's address when a proxy you trust stands in front, such as
    /// `CF-Connecting-IP` behind Cloudflare. Empty: the address of the connection. The limit on sign-in attempts
    /// counts by this address, so never name a header a visitor can set unchecked.
    pub client_ip_header: Option<String>,
}

impl Default for Web {
    fn default() -> Self {
        Self { public_url: None, session_days: 30, init_data_max_age_seconds: 3600, client_ip_header: None }
    }
}

/// go2rtc, the cameras' only client: live video and snapshots come from it.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Go2rtc {
    /// Its API, such as `http://wg:1984` in the stack of `deploy/compose.yaml`. Empty: no live video, no
    /// snapshots, and no detection.
    pub url: Option<String>,
    /// Its RTSP server, which the detectors read. Empty: the host of `url` with port 8554.
    pub rtsp_url: Option<String>,
}
