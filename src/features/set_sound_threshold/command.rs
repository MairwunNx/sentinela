use super::action::{Change, SetSoundThreshold};
use crate::entities::audit::Actor;
use crate::entities::session::Role;
use crate::shared::infra::notify::Text;
use crate::shared::lib::errors::AppError;

/// `/calibrate apply` from any two-way channel: the latest calibration's suggestions, as
/// `PUT /local/calibration/thresholds` with `{"apply": "suggested"}`. `/calibrate hallway 25` gives one camera's
/// threshold by hand.
pub async fn command(
    set_sound_threshold: &SetSoundThreshold,
    actor: Actor,
    role: Role,
    given: Option<(String, f64)>,
) -> Result<Text, AppError> {
    let change = match given {
        Some((camera, threshold)) => Change::Given(vec![(camera, Some(threshold))]),
        None => Change::Suggested,
    };
    let chosen = set_sound_threshold.run(actor, role, change).await?;
    let list =
        chosen.iter().map(|(camera, threshold)| format!("{camera} {:.1}", threshold.unwrap_or_default())).collect::<Vec<_>>().join(", ");
    Ok(Text::new(
        format!("Sound thresholds set, dB over the background: {list}."),
        format!("Umbrales de sonido puestos, dB sobre el fondo: {list}."),
        format!("Пороги звука заданы, дБ над фоном: {list}."),
    ))
}
