use super::super::model::Camera;
use crate::shared::lib::errors::AppError;

/// go2rtc's name of the camera's stream to watch: `<name>` for the main stream, `<name>-sub` for the substream,
/// as `deploy/compose.yaml` opens them. Only a listed camera that is on, and only while the home is guarded:
/// disarmed, nobody watches the people at home (decision-6).
pub fn stream_to_watch(cameras: &[Camera], name: &str, sub: bool, guarding: bool) -> Result<String, AppError> {
    let camera = cameras.iter().find(|camera| camera.name == name).ok_or_else(|| AppError::NotFound(format!("no camera {name}")))?;
    if !camera.enabled {
        return Err(AppError::Conflict(format!("camera {name} is off")));
    }
    if !guarding {
        return Err(AppError::Conflict("the home isn't guarded, so the cameras show nothing: arm first".into()));
    }
    Ok(if sub { format!("{}-sub", camera.name) } else { camera.name.clone() })
}
