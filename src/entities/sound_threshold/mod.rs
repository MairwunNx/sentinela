//! Each camera's threshold for sound: how many decibels over the background raise a `Sound` event. A calibration
//! suggests it, an admin confirms or sets it. A camera without a row takes `detection.sound_threshold_db`.

mod dal;
mod model;

pub use dal::{delete, list, put};
pub use model::{MIGRATIONS, SoundThreshold};
