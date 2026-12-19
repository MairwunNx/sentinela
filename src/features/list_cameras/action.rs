use crate::entities::camera::Camera;

/// The cameras of the config: their names, zones, and whether they're on and turn. Whether each one answers comes
/// with the link check (TASK-8).
pub struct ListCameras {
    cameras: Vec<Camera>,
}

impl ListCameras {
    pub fn new(cameras: Vec<Camera>) -> Self {
        Self { cameras }
    }

    pub fn run(&self) -> &[Camera] {
        &self.cameras
    }
}
