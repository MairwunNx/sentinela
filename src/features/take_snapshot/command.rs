use futures_util::future::join_all;

use super::action::TakeSnapshot;
use crate::entities::audit::Actor;
use crate::shared::infra::notify::{Answer, Attachment, AttachmentKind, Button, Part, Text};
use crate::shared::lib::errors::AppError;

/// A camera the bot shows: its name and whether it turns.
#[derive(Debug, Clone)]
pub struct CameraButtons {
    pub name: String,
    pub ptz: bool,
}

/// `/snap` or “📸 Snapshots” under an alert: a full-size picture of every camera, all taken at once, in albums of
/// up to 10, then the arrows of the cameras that turn. `/snap hallway` or a press under a camera: one picture with
/// its arrows under it.
pub async fn command(
    take_snapshot: &TakeSnapshot,
    actor: Actor,
    user: &str,
    cameras: &[CameraButtons],
    only: Option<&str>,
) -> Result<Answer, AppError> {
    let chosen: Vec<&CameraButtons> = cameras.iter().filter(|camera| only.is_none_or(|name| camera.name == name)).collect();
    if chosen.is_empty() {
        let name = only.unwrap_or_default();
        return Err(AppError::Rejected(Text::new(
            format!("no camera {name}"),
            format!("no hay cámara {name}"),
            format!("нет камеры {name}"),
        )));
    }
    let pictures = join_all(chosen.iter().map(|camera| take_snapshot.run(actor, user, &camera.name, false))).await;
    let mut files = Vec::new();
    let mut missing = Vec::new();
    for (camera, picture) in chosen.iter().zip(pictures) {
        match picture {
            Ok(jpeg) => files.push((camera, Attachment { kind: AttachmentKind::Photo, name: format!("{}.jpg", camera.name), bytes: jpeg })),
            Err(error) => {
                tracing::warn!(camera = camera.name, "No snapshot: {error}");
                missing.push(camera.name.clone());
            }
        }
    }
    let missing = (!missing.is_empty()).then(|| {
        let names = missing.join(", ");
        Text::new(
            format!("⚠️ No picture now: {names}."),
            format!("⚠️ Sin imagen ahora: {names}."),
            format!("⚠️ Сейчас без снимка: {names}."),
        )
    });
    // One camera: the picture with its own buttons.
    if let ([(camera, _)], true) = (files.as_slice(), only.is_some()) {
        let buttons = buttons(camera);
        let (camera, file) = files.pop().expect("one picture");
        return Ok(Answer::part(Part::file(Text::same(format!("📷 {}", camera.name)), file).with_buttons(buttons)));
    }
    let turning = files.iter().any(|(camera, _)| camera.ptz);
    let rows = files.iter().map(|(camera, _)| row(camera)).collect();
    let mut lines = Vec::new();
    if !files.is_empty() {
        lines.push(if !turning {
            Text::new("Take one again:", "Otra foto de una cámara:", "Снять одну ещё раз:")
        } else {
            Text::new("Turn a camera or take one again:", "Gira una cámara o haz otra foto:", "Повернуть камеру или снять ещё раз:")
        });
    }
    lines.extend(missing);
    let album = files.into_iter().map(|(_, file)| file).collect();
    Ok(Answer::part(Part::album(Text::join(&lines, "\n"), album).with_buttons(rows)))
}

/// One camera's row under an album: its name for a new picture, then its arrows if it turns.
fn row(camera: &CameraButtons) -> Vec<Button> {
    let name = &camera.name;
    let mut row = vec![Button::press(Text::same(format!("📷 {name}")), format!("snap-{name}"))];
    if camera.ptz {
        row.extend(arrows(name));
    }
    row
}

fn arrows(name: &str) -> Vec<Button> {
    [("⬅️", "left"), ("⬆️", "up"), ("⬇️", "down"), ("➡️", "right")]
        .into_iter()
        .map(|(arrow, direction)| Button::press(Text::same(arrow), format!("turn-{name}-{direction}")))
        .collect()
}

/// The arrows of a camera that turns, and a button for a new picture.
fn buttons(camera: &CameraButtons) -> Vec<Vec<Button>> {
    let mut rows = Vec::new();
    if camera.ptz {
        rows.push(arrows(&camera.name));
    }
    rows.push(vec![Button::press(Text::new("🔄 Again", "🔄 Otra vez", "🔄 Ещё раз"), format!("snap-{}", camera.name))]);
    rows
}
