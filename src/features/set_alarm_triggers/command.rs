use super::action::{Change, SetAlarmTriggers};
use crate::entities::alarm_trigger;
use crate::entities::audit::Actor;
use crate::entities::session::Role;
use crate::shared::infra::events::EventKind;
use crate::shared::infra::notify::{Answer, Text};
use crate::shared::lib::errors::AppError;

/// A switch under `/triggers`: turns one trigger on or off and redraws the switches in place.
pub async fn command(set_alarm_triggers: &SetAlarmTriggers, actor: Actor, role: Role, kind: &str) -> Result<Answer, AppError> {
    let kind = EventKind::parse(kind).ok_or_else(|| AppError::Rejected(Text::same(format!("{kind}?"))))?;
    let triggers = set_alarm_triggers.run(actor, role, Change::Toggle(kind)).await?;
    Ok(alarm_trigger::view(&triggers).editing())
}
