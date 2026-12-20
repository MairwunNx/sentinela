use super::action::ListRecipients;
use crate::shared::infra::notify::Text;
use crate::shared::lib::errors::AppError;

/// The line of `/status` about the people notifications don't reach yet, or None when they reach everyone.
pub async fn command(list_recipients: &ListRecipients) -> Result<Option<Text>, AppError> {
    let silent: Vec<String> = list_recipients.run().await?.into_iter().filter(|user| !user.reachable).map(|user| user.name).collect();
    if silent.is_empty() {
        return Ok(None);
    }
    let names = silent.join(", ");
    Ok(Some(Text::new(
        format!("Can't receive notifications: {names}. They have to open the bot and press Start."),
        format!("No pueden recibir notificaciones: {names}. Tienen que abrir el bot y pulsar Iniciar."),
        format!("Не могут получать уведомления: {names}. Им нужно открыть бота и нажать «Запустить»."),
    )))
}
