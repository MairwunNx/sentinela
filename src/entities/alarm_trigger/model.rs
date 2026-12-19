use crate::shared::infra::db::Migration;
use crate::shared::infra::events::EventKind;

/// The kinds that can raise the alarm. A camera going offline or online never does: the link's watch handles it.
pub const CAN_TRIGGER: [EventKind; 4] = [EventKind::Motion, EventKind::Person, EventKind::Sound, EventKind::Contact];

pub const MIGRATIONS: [Migration; 1] =
    [Migration { id: "2026-12-20-alarm-triggers", statements: &["CREATE TABLE alarm_triggers (kind VARCHAR(16) PRIMARY KEY)"] }];
