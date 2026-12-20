//! Incidents: the events of one window linked into one story, with its clips and who answered it.

mod dal;
mod lib;
mod model;

pub use dal::{create, from_row, update};
pub use lib::queries::{of_intrusion, open};
pub use model::{Incident, Kind, MIGRATIONS};
