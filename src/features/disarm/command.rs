use super::action::Disarm;
use crate::entities::audit::Actor;
use crate::entities::session::Role;
use crate::shared::infra::notify::Text;
use crate::shared::lib::errors::AppError;

/// `/disarm` or the button under an alert, from any two-way channel: the same action as `POST /local/disarm`.
pub async fn command(disarm: &Disarm, actor: Actor, role: Role, who: &str, incident: Option<i64>) -> Result<Text, AppError> {
    disarm.run(actor, role, who, incident).await?;
    Ok(Text::new("The guard is off.", "La vigilancia está desactivada.", "Охрана снята."))
}
