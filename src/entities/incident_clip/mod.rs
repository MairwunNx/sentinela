//! The clips an incident sent, by camera and span.

mod dal;
mod model;

pub use dal::create;
pub use model::{IncidentClip, MIGRATIONS};
