use tokio::sync::oneshot;

/// A command from any two-way channel or the web app. Each one runs the same feature's action as its HTTP route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Arm,
    Disarm,
    /// Silence the notifications for some minutes, 0 ends the pause.
    Mute {
        minutes: u32,
    },
    Status,
    Snapshots,
    Ack,
    /// Listen to the background for some minutes, the config's default without them.
    Calibrate {
        minutes: Option<u32>,
    },
    /// Take the latest calibration's suggested sound thresholds.
    CalibrateApply,
}

impl Command {
    /// `/arm`, `/disarm`, `/mute 30`, `/status`, `/snap`, `/calibrate 30`, `/calibrate apply`, also with the bot's
    /// name after an @.
    pub fn parse_text(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let head = words.next()?.strip_prefix('/')?;
        let name = head.split('@').next().unwrap_or(head).to_ascii_lowercase();
        let argument = words.next();
        match name.as_str() {
            "arm" => Some(Self::Arm),
            "disarm" => Some(Self::Disarm),
            "mute" => Some(Self::Mute { minutes: argument.map_or(Some(15), |text| text.parse().ok())? }),
            "status" | "start" => Some(Self::Status),
            "snap" => Some(Self::Snapshots),
            "calibrate" => match argument {
                None => Some(Self::Calibrate { minutes: None }),
                Some("apply") => Some(Self::CalibrateApply),
                Some(text) => Some(Self::Calibrate { minutes: Some(text.parse().ok()?) }),
            },
            _ => None,
        }
    }

    /// The payload a button carries: `disarm`, `mute-15`, `snapshots`, `ack`.
    pub fn parse_payload(payload: &str) -> Option<Self> {
        match payload.split_once('-') {
            Some(("mute", minutes)) => Some(Self::Mute { minutes: minutes.parse().ok()? }),
            Some(_) => None,
            None => match payload {
                "arm" => Some(Self::Arm),
                "disarm" => Some(Self::Disarm),
                "status" => Some(Self::Status),
                "snapshots" => Some(Self::Snapshots),
                "ack" => Some(Self::Ack),
                _ => None,
            },
        }
    }
}

/// What a sender may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    /// Arms, disarms, pauses, and watches.
    Control,
    /// Gets the alerts and watches.
    Watch,
}

/// What came in: a typed command or a pressed button with its signed token.
#[derive(Debug, Clone)]
pub enum Input {
    Text(String),
    Button(String),
}

/// One command from a channel, with the way back to the sender.
#[derive(Debug)]
pub struct Inbound {
    pub channel: &'static str,
    /// The sender on that channel, such as a Telegram user's ID.
    pub sender: String,
    pub input: Input,
    /// The answer, already in the sender's language.
    pub reply: oneshot::Sender<String>,
}
