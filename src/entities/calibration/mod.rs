//! Calibrations of the sound detector: each run listens to every camera's background for some minutes and keeps
//! one row per camera with the levels it heard and the threshold it suggests.

mod dal;
mod lib;
mod model;

pub use dal::{create, update};
pub use lib::queries::latest;
pub use lib::running::running_until;
pub use model::{Calibration, MIGRATIONS};
