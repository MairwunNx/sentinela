use super::super::model::{ArmingState, Mode};
use crate::shared::infra::notify::{Action, ActionKind, Text};
use crate::shared::lib::sign::Signer;

/// How long a button under an alert works.
const VALID_MS: i64 = 24 * 60 * 60 * 1000;

/// The buttons under the alert of the intrusion that began at `since`: disarm, because it's you, a pause of 15
/// minutes, the snapshots, the stills the incident kept, and for an alarm “I've got it”, which stops its repeat. Disarm and the pause name the
/// intrusion, so they do nothing once it is over. When the camera of `trigger` turns (it is in `turning`), its arrows
/// follow.
pub fn intrusion_buttons(signer: &Signer, now: i64, since: i64, alarm: bool, trigger: Option<&str>, turning: &[String]) -> Vec<Action> {
    let expires = (now + VALID_MS) / 1000;
    let mut buttons = vec![
        Action {
            kind: ActionKind::Disarm,
            label: Text::new("✅ It's me – disarm", "✅ Soy yo – desactivar", "✅ Это я — снять с охраны"),
            token: signer.sign(&format!("disarm-{since}"), expires),
        },
        Action {
            kind: ActionKind::Mute,
            label: Text::new("🔇 Pause for 15 min", "🔇 Pausa de 15 min", "🔇 Пауза на 15 мин"),
            token: signer.sign(&format!("mute-15-{since}"), expires),
        },
        Action {
            kind: ActionKind::Snapshots,
            label: Text::new("📸 Snapshots", "📸 Fotos", "📸 Снимки"),
            token: signer.sign("snapshots", expires),
        },
        Action {
            kind: ActionKind::Stills,
            label: Text::new("🖼 Incident stills", "🖼 Fotos del incidente", "🖼 Снимки инцидента"),
            token: signer.sign(&format!("stills-{since}"), expires),
        },
    ];
    if alarm {
        buttons.push(Action {
            kind: ActionKind::Ack,
            label: Text::new("👌 Got it", "👌 Recibido", "👌 Принял"),
            token: signer.sign(&format!("ack-{since}"), expires),
        });
    }
    let camera = trigger.and_then(|trigger| trigger.split('/').next()).filter(|camera| turning.iter().any(|name| name == camera));
    if let Some(camera) = camera {
        for (arrow, direction) in [("⬅️", "left"), ("⬆️", "up"), ("⬇️", "down"), ("➡️", "right")] {
            buttons.push(Action {
                kind: ActionKind::Turn,
                label: Text::same(arrow),
                token: signer.sign(&format!("turn-{camera}-{direction}"), expires),
            });
        }
    }
    buttons
}

/// The buttons under a warning that is no intrusion, such as a sound nobody moved after: disarm, because it's you,
/// a pause of 15 minutes, and the snapshots.
pub fn warning_buttons(signer: &Signer, now: i64) -> Vec<Action> {
    let expires = (now + VALID_MS) / 1000;
    vec![
        Action {
            kind: ActionKind::Disarm,
            label: Text::new("✅ It's me – disarm", "✅ Soy yo – desactivar", "✅ Это я — снять с охраны"),
            token: signer.sign("disarm", expires),
        },
        Action {
            kind: ActionKind::Mute,
            label: Text::new("🔇 Pause for 15 min", "🔇 Pausa de 15 min", "🔇 Пауза на 15 мин"),
            token: signer.sign("mute-15", expires),
        },
        Action {
            kind: ActionKind::Snapshots,
            label: Text::new("📸 Snapshots", "📸 Fotos", "📸 Снимки"),
            token: signer.sign("snapshots", expires),
        },
    ]
}

/// The key that groups an intrusion's alerts, from the moment it began.
pub fn incident_key(since: i64) -> String {
    format!("intrusion-{since}")
}

/// Whether the intrusion that began at `since` still goes on: the guard is in its entry delay or alarm, and the
/// latest intrusion, `started`, is this one.
pub fn incident_is_current(state: &ArmingState, started: Option<i64>, since: i64) -> bool {
    matches!(state.mode, Mode::EntryDelay | Mode::Alarm) && started == Some(since)
}

/// When the intrusion of a key began.
pub fn incident_since(key: &str) -> Option<i64> {
    key.strip_prefix("intrusion-")?.parse().ok()
}
