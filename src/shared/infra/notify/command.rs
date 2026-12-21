use tokio::sync::oneshot;

use super::model::{Language, Text};

/// A command from any two-way channel or the web app. Each one runs the same feature's action as its HTTP route.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// `/start`: the first word to the bot, which lets it write to you.
    Start,
    Help,
    /// Arm, `force` arms without the cameras that don't answer.
    Arm {
        force: bool,
    },
    /// Disarm, or with `incident`, a button under an alert, only while that intrusion goes on.
    Disarm {
        incident: Option<i64>,
    },
    /// Silence the notifications for some minutes, 0 ends the pause. `incident` as for [Command::Disarm].
    Mute {
        minutes: u32,
        incident: Option<i64>,
    },
    Status,
    /// A picture of every camera, or of one.
    Snapshots {
        camera: Option<String>,
    },
    /// The last minutes of a camera's recording.
    Clip {
        camera: Option<String>,
        minutes: Option<u32>,
    },
    /// A step of a camera that turns, then a new picture.
    Turn {
        camera: String,
        direction: String,
    },
    /// `I've got it` under the alarm that `since` began.
    Ack {
        since: i64,
    },
    /// The stills the intrusion that `since` began kept.
    Stills {
        since: i64,
    },
    /// The sound thresholds and the latest calibration, with buttons.
    CalibrationView,
    /// Listen to the background for some minutes, the config's default without them.
    Calibrate {
        minutes: Option<u32>,
    },
    /// Take the latest calibration's suggested sound thresholds.
    CalibrateApply,
    /// Set one camera's sound threshold, in dB over the background.
    CalibrateSet {
        camera: String,
        threshold_db: f64,
    },
    /// The alarm triggers, with a button for each.
    Triggers,
    /// Turn one alarm trigger on or off.
    Toggle {
        kind: String,
    },
    /// The language of your answers and alerts, or the buttons to choose it.
    Language {
        language: Option<Language>,
    },
    /// A siren to set as this chat's notification sound.
    Tone,
    /// The web app inside Telegram, on the live video.
    Live,
    /// The web app inside Telegram, on the archive of the recordings.
    Archive,
}

impl Command {
    /// `/arm`, `/mute 30`, `/snap hallway`, `/clip hallway 2`, `/calibrate 30`, `/calibrate apply`,
    /// `/calibrate hallway 25`, `/language es`, also with the bot's name after an @. None for anything else.
    pub fn parse_text(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let head = words.next()?.strip_prefix('/')?;
        let name = head.split('@').next().unwrap_or(head).to_ascii_lowercase();
        let arguments: Vec<&str> = words.collect();
        let first = arguments.first().copied();
        let number = |text: &str| text.parse::<u32>().ok();
        match name.as_str() {
            "start" => Some(Self::Start),
            "help" => Some(Self::Help),
            "arm" => Some(Self::Arm { force: false }),
            "disarm" => Some(Self::Disarm { incident: None }),
            "mute" => Some(Self::Mute { minutes: first.map_or(Some(15), number)?, incident: None }),
            "status" => Some(Self::Status),
            "snap" => Some(Self::Snapshots { camera: first.map(str::to_owned) }),
            "clip" => {
                // `/clip`, `/clip 3`, `/clip hallway`, `/clip hallway 3`.
                let (camera, minutes) = match (first, arguments.get(1)) {
                    (Some(word), None) if number(word).is_some() => (None, number(word)),
                    (Some(word), None) => (Some(word.to_owned()), None),
                    (Some(word), Some(minutes)) => (Some(word.to_owned()), Some(number(minutes)?)),
                    (None, _) => (None, None),
                };
                Some(Self::Clip { camera, minutes })
            }
            "calibrate" => match (first, arguments.get(1)) {
                (None, _) => Some(Self::CalibrationView),
                (Some("apply"), _) => Some(Self::CalibrateApply),
                (Some(camera), Some(threshold)) => {
                    Some(Self::CalibrateSet { camera: camera.to_owned(), threshold_db: threshold.replace(',', ".").parse().ok()? })
                }
                (Some(minutes), None) => Some(Self::Calibrate { minutes: Some(number(minutes)?) }),
            },
            "triggers" => Some(Self::Triggers),
            "language" => Some(Self::Language {
                language: match first {
                    Some(code) => Some(Language::parse(code)?),
                    None => None,
                },
            }),
            "tone" => Some(Self::Tone),
            "live" => Some(Self::Live),
            "archive" => Some(Self::Archive),
            _ => None,
        }
    }

    /// The payload a button carries, signed: `disarm`, `disarm-<since>`, `mute-15`, `mute-15-<since>`, `snapshots`, `snap-hallway`, `ack-<since>`, `stills-<since>`,
    /// `turn-hallway-left`, `trigger-motion`, `language-es`, `calibrate-30`, `calibrate-apply`, `arm-force`.
    pub fn parse_payload(payload: &str) -> Option<Self> {
        match payload.split_once('-') {
            Some(("mute", rest)) => {
                let (minutes, incident) = match rest.split_once('-') {
                    Some((minutes, since)) => (minutes, Some(since.parse().ok()?)),
                    None => (rest, None),
                };
                Some(Self::Mute { minutes: minutes.parse().ok()?, incident })
            }
            Some(("disarm", since)) => Some(Self::Disarm { incident: Some(since.parse().ok()?) }),
            Some(("snap", camera)) => Some(Self::Snapshots { camera: Some(camera.to_owned()) }),
            Some(("ack", since)) => Some(Self::Ack { since: since.parse().ok()? }),
            Some(("stills", since)) => Some(Self::Stills { since: since.parse().ok()? }),
            Some(("turn", rest)) => {
                let (camera, direction) = rest.rsplit_once('-')?;
                Some(Self::Turn { camera: camera.to_owned(), direction: direction.to_owned() })
            }
            Some(("trigger", kind)) => Some(Self::Toggle { kind: kind.to_owned() }),
            Some(("language", code)) => Some(Self::Language { language: Some(Language::parse(code)?) }),
            Some(("calibrate", "apply")) => Some(Self::CalibrateApply),
            Some(("calibrate", minutes)) => Some(Self::Calibrate { minutes: Some(minutes.parse().ok()?) }),
            Some(("arm", "force")) => Some(Self::Arm { force: true }),
            Some(_) => None,
            None => match payload {
                "arm" => Some(Self::Arm { force: false }),
                "disarm" => Some(Self::Disarm { incident: None }),
                "status" => Some(Self::Status),
                "snapshots" => Some(Self::Snapshots { camera: None }),
                "triggers" => Some(Self::Triggers),
                "language" => Some(Self::Language { language: None }),
                _ => None,
            },
        }
    }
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
    /// The sender's name on that channel, such as a Telegram username, if they have one.
    pub username: Option<String>,
    pub input: Input,
    pub reply: oneshot::Sender<Reply>,
}

/// The answer to a command and the language to read it in.
#[derive(Debug)]
pub struct Reply {
    pub answer: Answer,
    pub language: Language,
}

/// What a command answers: one or more messages, each in every language.
#[derive(Debug, Default)]
pub struct Answer {
    pub parts: Vec<Part>,
    /// A pressed button rewrites the message it sits under with the first part, instead of a new message.
    pub edit: bool,
}

impl Answer {
    pub fn text(text: Text) -> Self {
        Self { parts: vec![Part::text(text)], edit: false }
    }

    pub fn part(part: Part) -> Self {
        Self { parts: vec![part], edit: false }
    }

    pub fn editing(mut self) -> Self {
        self.edit = true;
        self
    }

    /// Every button's payload, to sign before it leaves.
    pub fn payloads_mut(&mut self) -> impl Iterator<Item = &mut String> {
        self.parts.iter_mut().flat_map(|part| part.buttons.iter_mut().flatten()).filter_map(|button| match button {
            Button::Press { payload, .. } => Some(payload),
            Button::Open { .. } => None,
        })
    }
}

/// One message: its text, the files it carries, and the buttons under it or the keyboard it brings.
#[derive(Debug)]
pub struct Part {
    pub text: Text,
    /// One file goes with the text as its caption. More go as albums of up to 10, each file captioned with its
    /// name, and the text with the buttons follows them.
    pub files: Vec<Attachment>,
    pub buttons: Vec<Vec<Button>>,
    /// The keyboard that stays under the chat's input, each label sent back as text when pressed. A message carries
    /// either buttons or the keyboard.
    pub keyboard: Vec<Vec<Text>>,
}

impl Part {
    pub fn text(text: Text) -> Self {
        Self { text, files: Vec::new(), buttons: Vec::new(), keyboard: Vec::new() }
    }

    pub fn file(text: Text, file: Attachment) -> Self {
        Self { text, files: vec![file], buttons: Vec::new(), keyboard: Vec::new() }
    }

    pub fn album(text: Text, files: Vec<Attachment>) -> Self {
        Self { text, files, buttons: Vec::new(), keyboard: Vec::new() }
    }

    pub fn with_buttons(mut self, buttons: Vec<Vec<Button>>) -> Self {
        self.buttons = buttons;
        self
    }

    pub fn with_keyboard(mut self, keyboard: Vec<Vec<Text>>) -> Self {
        self.keyboard = keyboard;
        self
    }
}

/// A file sent with a message.
#[derive(Debug)]
pub struct Attachment {
    pub kind: AttachmentKind,
    /// Such as `hallway.jpg`: the name the chat shows, and without its extension the caption in an album.
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentKind {
    Photo,
    Video,
    Audio,
}

/// A button under a message.
#[derive(Debug, Clone)]
pub enum Button {
    /// Runs a command: the payload of [Command::parse_payload], signed before it leaves.
    Press { label: Text, payload: String },
    /// Opens the web app inside the chat at `url`.
    Open { label: Text, url: String },
}

impl Button {
    pub fn press(label: Text, payload: impl Into<String>) -> Self {
        Self::Press { label, payload: payload.into() }
    }
}
