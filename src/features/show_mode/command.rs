use super::action::ShowMode;
use crate::entities::arming::Mode;
use crate::entities::session::Role;
use crate::shared::infra::notify::{Answer, Button, Part, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// `/status` from any two-way channel: the same action as `GET /local/mode`, with the next steps as buttons.
/// A viewer sees only the buttons that watch.
pub async fn command(show_mode: &ShowMode, role: Role) -> Result<Answer, AppError> {
    let state = show_mode.run().await?;
    let now = now_ms();
    let minutes = |until: i64| (until - now).max(0) / 60_000 + 1;
    let mode = match state.mode {
        Mode::Disarmed => Text::new("⚪️ The guard is off", "⚪️ La vigilancia está desactivada", "⚪️ Охрана снята"),
        Mode::Arming => {
            let seconds = state.deadline.map_or(0, |deadline| (deadline - now).max(0) / 1000);
            Text::new(
                format!("🟡 Arming: on in {seconds} s"),
                format!("🟡 Activando: en {seconds} s"),
                format!("🟡 Ставлю на охрану: через {seconds} с"),
            )
        }
        Mode::Armed => Text::new("🟢 The guard is on", "🟢 La vigilancia está activada", "🟢 Охрана включена"),
        Mode::EntryDelay => Text::new(
            "🟠 Someone came in: disarm, or the alarm starts",
            "🟠 Alguien ha entrado: desactiva o salta la alarma",
            "🟠 Кто-то вошёл: снимите охрану, иначе тревога",
        ),
        Mode::Alarm => Text::new("🔴 ALARM", "🔴 ALARMA", "🔴 ТРЕВОГА"),
    };
    let mut lines = vec![mode];
    if let Some(trigger) = state.trigger.as_deref().filter(|_| matches!(state.mode, Mode::EntryDelay | Mode::Alarm)) {
        lines.push(Text::new(format!("📍 {trigger}"), format!("📍 {trigger}"), format!("📍 {trigger}")));
    }
    let paused = state.pause_until.filter(|until| *until > now);
    if let Some(until) = paused {
        let left = minutes(until);
        lines.push(Text::new(
            format!("🔇 Notifications paused for {left} more min"),
            format!("🔇 Notificaciones en pausa {left} min más"),
            format!("🔇 Уведомления на паузе ещё {left} мин"),
        ));
    }
    let arm = Button::press(Text::new("🛡 Arm", "🛡 Activar", "🛡 На охрану"), "arm");
    let disarm = Button::press(Text::new("🔓 Disarm", "🔓 Desactivar", "🔓 Снять"), "disarm");
    let mute = Button::press(Text::new("🔇 Pause 15 min", "🔇 Pausa 15 min", "🔇 Пауза 15 мин"), "mute-15");
    let unmute = Button::press(Text::new("🔔 End the pause", "🔔 Quitar la pausa", "🔔 Снять паузу"), "mute-0");
    let snapshots = Button::press(Text::new("📸 Snapshots", "📸 Fotos", "📸 Снимки"), "snapshots");
    let mut first = match state.mode {
        Mode::Disarmed => vec![arm],
        Mode::Arming | Mode::Armed => vec![disarm, if paused.is_some() { unmute.clone() } else { mute }],
        Mode::EntryDelay | Mode::Alarm => vec![disarm],
    };
    if paused.is_some() && state.mode == Mode::Disarmed {
        first.push(unmute);
    }
    let rows = if role == Role::Admin { vec![first, vec![snapshots]] } else { vec![vec![snapshots]] };
    Ok(Answer::part(Part::text(Text::join(&lines, "\n")).with_buttons(rows)))
}
