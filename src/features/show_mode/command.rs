use super::action::ShowMode;
use crate::entities::arming::Mode;
use crate::shared::infra::notify::Text;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// `/status` from any two-way channel: the same action as `GET /local/mode`.
pub async fn command(show_mode: &ShowMode) -> Result<Text, AppError> {
    let state = show_mode.run().await?;
    let mode = match state.mode {
        Mode::Disarmed => Text::new("off", "desactivada", "снята"),
        Mode::Arming => Text::new("starting", "activándose", "включается"),
        Mode::Armed => Text::new("on", "activada", "включена"),
        Mode::EntryDelay => {
            Text::new("someone came in, waiting to be disarmed", "alguien ha entrado, esperando", "кто-то вошёл, жду снятия")
        }
        Mode::Alarm => Text::new("ALARM", "ALARMA", "ТРЕВОГА"),
    };
    let paused = state.pause_until.filter(|until| *until > now_ms()).map(|until| (until - now_ms()) / 60_000 + 1);
    Ok(match paused {
        Some(minutes) => Text::new(
            format!("Guard: {}. Notifications paused for {minutes} more min.", mode.en),
            format!("Vigilancia: {}. Notificaciones en pausa {minutes} min más.", mode.es),
            format!("Охрана: {}. Уведомления на паузе ещё {minutes} мин.", mode.ru),
        ),
        None => Text::new(format!("Guard: {}.", mode.en), format!("Vigilancia: {}.", mode.es), format!("Охрана: {}.", mode.ru)),
    })
}
