use crate::entities::alarm_trigger::{self, CAN_TRIGGER, Triggers};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::session::{self, Role};
use crate::shared::infra::db::Db;
use crate::shared::infra::events::EventKind;
use crate::shared::infra::notify::Text;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// What to change.
#[derive(Debug, Clone)]
pub enum Change {
    /// This set, or `None` for the config's.
    Set(Option<Vec<EventKind>>),
    /// Switch one kind on or off in the set in force.
    Toggle(EventKind),
}

/// Chooses which events raise the alarm while guarded, or with none goes back to the config's set. The choice
/// survives restarts and lands in the journal.
pub struct SetAlarmTriggers {
    db: Db,
    defaults: Vec<EventKind>,
}

impl SetAlarmTriggers {
    pub fn new(db: Db, defaults: Vec<EventKind>) -> Self {
        Self { db, defaults }
    }

    /// Only an admin chooses.
    pub async fn run(&self, actor: Actor, role: Role, change: Change) -> Result<Triggers, AppError> {
        session::require_admin(role)?;
        let mut tx = self.db.begin().await?;
        let kinds = match change {
            Change::Set(kinds) => kinds,
            Change::Toggle(kind) => {
                let mut kinds = alarm_trigger::effective(alarm_trigger::list(&mut tx).await?, &self.defaults).kinds;
                if kinds.contains(&kind) {
                    kinds.retain(|known| *known != kind);
                    if kinds.is_empty() {
                        return Err(AppError::Refused(Text::new(
                            "at least one trigger stays on",
                            "al menos un disparador queda activado",
                            "хотя бы один триггер должен остаться",
                        )));
                    }
                } else {
                    kinds.push(kind);
                }
                Some(kinds)
            }
        };
        let mut chosen = Vec::new();
        if let Some(kinds) = &kinds {
            if kinds.is_empty() {
                return Err(AppError::InvalidInput("name at least one trigger, or send null for the config's set".into()));
            }
            for kind in kinds {
                if !CAN_TRIGGER.contains(kind) {
                    return Err(AppError::InvalidInput(format!(
                        "{} can't raise the alarm: only motion, person, sound, contact",
                        kind.as_str()
                    )));
                }
                if !chosen.contains(kind) {
                    chosen.push(*kind);
                }
            }
        }
        alarm_trigger::replace(&mut tx, &chosen).await?;
        let triggers = alarm_trigger::effective(chosen, &self.defaults);
        let names = triggers.kinds.iter().map(|kind| kind.as_str()).collect::<Vec<_>>().join(", ");
        let detail = if triggers.saved { names } else { format!("{names} (the config's)") };
        audit::create(
            &mut tx,
            &AuditEntry { at: now_ms(), actor, action: "triggers", from_mode: None, to_mode: None, detail: Some(detail) },
        )
        .await?;
        tx.commit().await?;
        tracing::info!(actor = actor.as_str(), triggers = ?triggers.kinds, saved = triggers.saved, "Alarm triggers set");
        Ok(triggers)
    }
}
