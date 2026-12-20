//! The stills an incident kept: what its alerts showed, in the bucket next to its recordings.

mod dal;
mod lib;
mod model;

pub use dal::{create, delete, find, from_row, set_uploaded};
pub use lib::file::read;
pub use model::{IncidentStill, MIGRATIONS, NewStill};
