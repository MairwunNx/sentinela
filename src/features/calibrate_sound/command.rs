use super::action::CalibrateSound;
use crate::entities::audit::Actor;
use crate::entities::session::Role;
use crate::shared::infra::notify::Text;
use crate::shared::lib::errors::AppError;

/// `/calibrate` or `/calibrate 10` from any two-way channel: the same action as `POST /local/calibration`.
pub async fn command(calibrate_sound: &CalibrateSound, actor: Actor, role: Role, minutes: Option<u32>) -> Result<Text, AppError> {
    let started = calibrate_sound.run(actor, role, minutes).await?;
    let minutes = (started.ends_at - started.started_at) / 60_000;
    let cameras = started.cameras.join(", ");
    Ok(Text::new(
        format!("Listening to the background for {minutes} min: {cameras}. Keep the home quiet, the result comes here."),
        format!("Escuchando el fondo durante {minutes} min: {cameras}. Mantén la casa en silencio, el resultado llegará aquí."),
        format!("Слушаю фон {minutes} мин: {cameras}. Пусть дома будет тихо, результат придёт сюда."),
    ))
}
