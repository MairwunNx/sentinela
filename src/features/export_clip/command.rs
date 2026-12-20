use super::action::ExportClip;
use crate::entities::audit::Actor;
use crate::shared::infra::notify::{Answer, Attachment, AttachmentKind, Part, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::{now_ms, utc_stamp};

/// The longest clip the bot cuts, in minutes.
const MOST_MINUTES: u32 = 10;

/// `/clip hallway 3`: the last minutes of a camera's recording as a video with sound, 1 minute by default.
pub async fn command(export_clip: &ExportClip, actor: Actor, user: &str, camera: &str, minutes: Option<u32>) -> Result<Answer, AppError> {
    let minutes = minutes.unwrap_or(1);
    if minutes == 0 || minutes > MOST_MINUTES {
        return Err(AppError::Rejected(Text::new(
            format!("a clip lasts 1 to {MOST_MINUTES} minutes"),
            format!("un clip dura de 1 a {MOST_MINUTES} minutos"),
            format!("клип длится от 1 до {MOST_MINUTES} минут"),
        )));
    }
    let to = now_ms();
    let clip = export_clip.run(actor, user, camera, to - i64::from(minutes) * 60_000, to).await?;
    let seconds = (clip.to - clip.from) / 1000;
    let file = Attachment { kind: AttachmentKind::Video, name: format!("{camera}-{}.mp4", utc_stamp(clip.from)), bytes: clip.bytes };
    let stream = clip.stream.as_str();
    Ok(Answer::part(Part::file(
        Text::new(
            format!("{camera}, the last {seconds} s ({stream})."),
            format!("{camera}, los últimos {seconds} s ({stream})."),
            format!("{camera}, последние {seconds} с ({stream})."),
        ),
        file,
    )))
}
