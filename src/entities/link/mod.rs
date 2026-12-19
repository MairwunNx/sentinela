//! The link to the home: what the last checks saw of each camera and the router, and the outages announced.
//! Kept in memory: the checks rebuild it every few seconds. Only the outages outlive a restart, in
//! `service_state`, under [OUTAGE_PREFIX].

mod board;
mod lib;
mod model;

pub use board::LinkBoard;
pub use lib::watch::{Notice, follow};
pub use model::{LinkState, Outage, Target};

/// The names under which `service_state` keeps the outages: `link_outage:camera:hallway`.
pub const OUTAGE_PREFIX: &str = "link_outage:";
