use super::super::model::Camera;
use crate::shared::lib::errors::AppError;

/// go2rtc's name of the camera's stream to watch: `<name>` for the main stream, `<name>-sub` for the substream,
/// as `deploy/compose.yaml` opens them. Only a listed camera that is on. Any mode will do: go2rtc dials the camera
/// only while someone watches, and the recording still runs only while the home is guarded (decision-6).
pub fn stream_to_watch(cameras: &[Camera], name: &str, sub: bool) -> Result<String, AppError> {
    let camera = cameras.iter().find(|camera| camera.name == name).ok_or_else(|| AppError::NotFound(format!("no camera {name}")))?;
    if !camera.enabled {
        return Err(AppError::Conflict(format!("camera {name} is off")));
    }
    Ok(if sub { format!("{}-sub", camera.name) } else { camera.name.clone() })
}
