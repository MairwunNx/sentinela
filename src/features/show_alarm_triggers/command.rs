use super::action::ShowAlarmTriggers;
use crate::entities::alarm_trigger;
use crate::shared::infra::notify::Answer;
use crate::shared::lib::errors::AppError;

/// `/triggers`: what raises the alarm, with a switch for each.
pub async fn command(show_alarm_triggers: &ShowAlarmTriggers) -> Result<Answer, AppError> {
    Ok(alarm_trigger::view(&show_alarm_triggers.run().await?))
}
