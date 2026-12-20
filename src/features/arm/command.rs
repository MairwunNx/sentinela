use super::action::Arm;
use crate::entities::arming::Mode;
use crate::entities::audit::Actor;
use crate::entities::session::Role;
use crate::shared::infra::notify::{Answer, Button, Part, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// `/arm` from any two-way channel: the same action as `POST /local/arm`. When a camera doesn't answer, the
/// refusal comes with “Arm anyway”, which repeats it confirmed, as `?confirm=true` does.
pub async fn command(arm: &Arm, actor: Actor, role: Role, confirmed: bool) -> Result<Answer, AppError> {
    let state = match arm.run(actor, role, confirmed).await {
        Ok(state) => state,
        // The action's refusal for a camera out of reach starts so: only that one may be confirmed.
        Err(AppError::Refused(why)) if !confirmed && why.en.starts_with("no link to") => {
            let text = Text::new(format!("Can't yet: {}.", why.en), format!("Todavía no: {}.", why.es), format!("Пока нет: {}.", why.ru));
            let button = Button::press(Text::new("⚠️ Arm anyway", "⚠️ Activar igualmente", "⚠️ Поставить всё равно"), "arm-force");
            return Ok(Answer::part(Part::text(text).with_buttons(vec![vec![button]])));
        }
        Err(error) => return Err(error),
    };
    Ok(Answer::text(match (state.mode, state.deadline) {
        (Mode::Arming, Some(deadline)) => {
            let seconds = (deadline - now_ms()).max(0) / 1000;
            Text::new(
                format!("Arming: the guard starts in {seconds} s."),
                format!("Activando: la vigilancia empieza en {seconds} s."),
                format!("Ставлю на охрану: она начнётся через {seconds} с."),
            )
        }
        _ => Text::new("The guard is on.", "La vigilancia está activada.", "Охрана включена."),
    }))
}
