use super::action::PauseAlerts;
use crate::entities::audit::Actor;
use crate::entities::session::Role;
use crate::shared::infra::notify::Text;
use crate::shared::lib::errors::AppError;

/// `/mute 30` or the button under an alert, from any two-way channel: the same action as `POST /local/pause`.
pub async fn command(pause_alerts: &PauseAlerts, actor: Actor, role: Role, minutes: u32, incident: Option<i64>) -> Result<Text, AppError> {
    pause_alerts.run(actor, role, minutes, incident).await?;
    Ok(if minutes > 0 {
        Text::new(
            format!("Notifications are paused for {minutes} min."),
            format!("Notificaciones en pausa durante {minutes} min."),
            format!("Уведомления на паузе на {minutes} мин."),
        )
    } else {
        Text::new("Notifications are back on.", "Las notificaciones vuelven.", "Уведомления снова включены.")
    })
}
