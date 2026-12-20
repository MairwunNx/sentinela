//! Who acknowledged an alarm: the first “I've got it” stops the repeat for everyone.

mod dal;
mod model;

pub use dal::{create, read};
pub use model::{AlarmAck, MIGRATIONS};
