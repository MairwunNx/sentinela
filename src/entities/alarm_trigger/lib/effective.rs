use crate::shared::infra::events::EventKind;

/// The set in force and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Triggers {
    pub kinds: Vec<EventKind>,
    /// True when the bot or the web app chose it, false for the config's set.
    pub saved: bool,
}

/// The saved set, or the config's when nobody chose one.
pub fn effective(saved: Vec<EventKind>, defaults: &[EventKind]) -> Triggers {
    if saved.is_empty() { Triggers { kinds: defaults.to_vec(), saved: false } } else { Triggers { kinds: saved, saved: true } }
}
