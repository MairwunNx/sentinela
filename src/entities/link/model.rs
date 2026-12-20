/// What the link check follows: a camera, the router at the far end of the tunnel, or the whole home at once.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    Camera(String),
    Router,
    /// Every camera and the router together: no link or no power at home.
    Home,
}

impl Target {
    pub fn key(&self) -> String {
        match self {
            Self::Camera(name) => format!("camera:{name}"),
            Self::Router => "router".into(),
            Self::Home => "home".into(),
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        match key {
            "router" => Some(Self::Router),
            "home" => Some(Self::Home),
            _ => key.strip_prefix("camera:").filter(|name| !name.is_empty()).map(|name| Self::Camera(name.to_owned())),
        }
    }

    pub fn camera(&self) -> Option<&str> {
        match self {
            Self::Camera(name) => Some(name),
            _ => None,
        }
    }
}

/// One camera's link, as the last checks saw it.
#[derive(Debug, Clone, Default)]
pub struct CameraLink {
    pub name: String,
    /// Whether its RTSP port took a connection at the last check. None before the first one.
    pub rtsp_up: Option<bool>,
    /// Since when the port has refused, in milliseconds since the Unix epoch.
    pub rtsp_down_since: Option<i64>,
    /// When a check last saw new video packets from go2rtc.
    pub last_video: Option<i64>,
    /// When a check last saw new audio packets.
    pub last_audio: Option<i64>,
    /// The counts go2rtc gave at the last check, to tell new packets from old ones. None before the first.
    pub video_packets: Option<u64>,
    pub audio_packets: Option<u64>,
}

/// The router's link: whether it answers a ping in the tunnel, and how fast.
#[derive(Debug, Clone, Default)]
pub struct RouterLink {
    pub up: Option<bool>,
    pub down_since: Option<i64>,
    /// The last ping's round trip in milliseconds: the tunnel's latency. None when it went unanswered.
    pub round_trip_ms: Option<f64>,
}

/// An outage that began at `since`. A silent one is part of a larger one, announced only as that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outage {
    pub target: Target,
    pub since: i64,
    pub silent: bool,
}

impl Outage {
    /// How `service_state` keeps it: `1797722889000` or `1797722889000 silent`.
    pub fn value(&self) -> String {
        if self.silent { format!("{} silent", self.since) } else { self.since.to_string() }
    }

    pub fn parse(target: Target, value: &str) -> Option<Self> {
        let (since, silent) = match value.split_once(' ') {
            Some((since, "silent")) => (since, true),
            _ => (value, false),
        };
        Some(Self { target, since: since.parse().ok()?, silent })
    }
}

/// The whole link.
#[derive(Debug, Clone, Default)]
pub struct LinkState {
    pub cameras: Vec<CameraLink>,
    /// None when no router is checked.
    pub router: Option<RouterLink>,
    /// Since when the streams have been open: frames are due from then on. None while disarmed.
    pub streams_since: Option<i64>,
    pub outages: Vec<Outage>,
    /// Whether the outages came back from the database after the start.
    pub restored: bool,
}
