use crate::shared::infra::notify::{Action, ActionKind, Text};
use crate::shared::lib::sign::Signer;

/// How long a button under an alert works.
const VALID_MS: i64 = 24 * 60 * 60 * 1000;

/// The buttons under an intrusion's alert: disarm, because it's you, or a pause of 15 minutes.
pub fn intrusion_buttons(signer: &Signer, now: i64) -> Vec<Action> {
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
    ]
}

/// The key that groups an intrusion's alerts, from the moment it began.
pub fn incident_key(since: i64) -> String {
    format!("intrusion-{since}")
}
