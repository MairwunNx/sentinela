//! The set of events that raise the alarm, as the bot or the web app last chose it. An empty table means nobody
//! chose yet: the set from the config applies.

mod dal;
mod lib;
mod model;

pub use dal::{list, replace};
pub use lib::effective::{Triggers, effective};
pub use lib::view::view;
pub use model::{CAN_TRIGGER, MIGRATIONS};
