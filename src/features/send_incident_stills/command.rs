use super::action::SendIncidentStills;
use crate::shared::infra::notify::{Answer, Attachment, AttachmentKind, Part, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::utc_iso;

/// The most stills one press sends: one album.
const MOST: usize = 10;

/// “🖼 Incident stills” under an intrusion's alert: what its alerts showed in one album, each still captioned with its
/// camera and time. A long alarm keeps more than an album holds: the first still and the latest ones go, and the
/// text says how many the web app shows.
pub async fn command(send_incident_stills: &SendIncidentStills, since: i64) -> Result<Answer, AppError> {
    let mut stills = send_incident_stills.run(since).await?;
    let total = stills.len();
    if total > MOST {
        stills.drain(1..=total - MOST);
    }
    if stills.is_empty() {
        return Ok(Answer::text(Text::new(
            "🖼 This incident has no stills yet.",
            "🖼 Este incidente aún no tiene fotos.",
            "🖼 У этого инцидента пока нет снимков.",
        )));
    }
    let count = stills.len();
    let one = (count == 1).then(|| still_name(&stills[0].0.camera, stills[0].0.taken_at));
    let files = stills
        .into_iter()
        .map(|(still, jpeg)| Attachment {
            kind: AttachmentKind::Photo,
            name: format!("{}.jpg", still_name(&still.camera, still.taken_at)),
            bytes: jpeg,
        })
        .collect();
    // A lone still goes with the text as its caption, so the text names it.
    if let Some(name) = one {
        return Ok(Answer::part(Part::album(Text::same(format!("🖼 {name}")), files)));
    }
    let text = if total > count {
        Text::new(
            format!("🖼 The first and the latest {} of the incident's {total} stills. The web app shows them all.", count - 1),
            format!("🖼 La primera y las últimas {} de las {total} fotos del incidente. La app web las muestra todas.", count - 1),
            format!("🖼 Первый и последние {} из {total} снимков инцидента. Все — в веб-приложении.", count - 1),
        )
    } else {
        Text::new(
            format!("🖼 The incident's stills: {count}."),
            format!("🖼 Fotos del incidente: {count}."),
            format!("🖼 Снимки инцидента: {count}."),
        )
    };
    Ok(Answer::part(Part::album(text, files)))
}

/// `hallway 2026-12-20 22:03:15 UTC`: the caption of a still in an album.
fn still_name(camera: &str, taken_at: i64) -> String {
    format!("{camera} {}", utc_iso(taken_at).replace('T', " ").replace('Z', " UTC"))
}
