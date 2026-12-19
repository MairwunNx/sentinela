use super::action::Arm;
use crate::entities::arming::Mode;
use crate::entities::audit::Actor;
use crate::entities::session::Role;
use crate::shared::infra::notify::Text;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// `/arm` from any two-way channel: the same action as `POST /local/arm`.
pub async fn command(arm: &Arm, actor: Actor, role: Role) -> Result<Text, AppError> {
    let state = arm.run(actor, role, false).await?;
    Ok(match (state.mode, state.deadline) {
        (Mode::Arming, Some(deadline)) => {
            let seconds = (deadline - now_ms()).max(0) / 1000;
            Text::new(
                format!("Arming: the guard starts in {seconds} s."),
                format!("Activando: la vigilancia empieza en {seconds} s."),
                format!("Ставлю на охрану: она начнётся через {seconds} с."),
            )
        }
        _ => Text::new("The guard is on.", "La vigilancia está activada.", "Охрана включена."),
    })
}
