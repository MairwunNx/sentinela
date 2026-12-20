use super::action::{AcknowledgeAlarm, Acknowledged};
use crate::entities::audit::Actor;
use crate::shared::infra::notify::{Answer, Text};
use crate::shared::lib::errors::AppError;

/// The “I've got it” button under an alarm.
pub async fn command(
    acknowledge_alarm: &AcknowledgeAlarm,
    actor: Actor,
    user_id: &str,
    name: &str,
    since: i64,
) -> Result<Answer, AppError> {
    Ok(Answer::text(match acknowledge_alarm.run(actor, user_id, name, since).await? {
        Acknowledged::Now => Text::new(
            "You took the alarm: the repeats stopped.",
            "Tienes la alarma: las repeticiones pararon.",
            "Вы приняли тревогу: повторы остановлены.",
        ),
        Acknowledged::Already(ack) => Text::new(
            format!("{} took this alarm already.", ack.name),
            format!("{} ya recibió esta alarma.", ack.name),
            format!("Эта тревога уже принята: {}.", ack.name),
        ),
    }))
}
