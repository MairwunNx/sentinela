use crate::entities::arming::{self, ArmingState};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::session::{self, Role};
use crate::shared::infra::db::Db;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::text::Text;
use crate::shared::lib::time::now_ms;

/// Silences notifications for some minutes, or ends the pause with 0. The guard keeps watching and recording.
pub struct PauseAlerts {
    db: Db,
}

/// A day: a longer silence is a disarmed guard in disguise.
const MAX_MINUTES: u32 = 24 * 60;

impl PauseAlerts {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    /// Only an admin pauses.
    /// With `incident`, a button under an intrusion's alert, only while that intrusion goes on.
    pub async fn run(&self, actor: Actor, role: Role, minutes: u32, incident: Option<i64>) -> Result<ArmingState, AppError> {
        session::require_admin(role)?;
        if minutes > MAX_MINUTES {
            return Err(AppError::Rejected(Text::new(
                format!("a pause lasts at most {MAX_MINUTES} minutes"),
                format!("una pausa dura como mucho {MAX_MINUTES} minutos"),
                format!("пауза длится не больше {MAX_MINUTES} минут"),
            )));
        }
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let mut state = arming::read(&mut tx).await?;
        if let Some(since) = incident
            && !arming::incident_is_current(&state, audit::intrusion_start(&mut tx).await?, since)
        {
            return Err(AppError::Refused(Text::new("this alert is over", "este aviso ya terminó", "эта тревога уже закончилась")));
        }
        state.pause_until = (minutes > 0).then(|| now + i64::from(minutes) * 60_000);
        arming::update(&mut tx, &state).await?;
        let (action, detail) = if minutes > 0 { ("pause", Some(format!("{minutes} min"))) } else { ("resume", None) };
        audit::create(&mut tx, &AuditEntry { at: now, actor, action, from_mode: None, to_mode: None, detail }).await?;
        tx.commit().await?;
        Ok(state)
    }
}
