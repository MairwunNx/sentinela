use std::sync::Arc;

use crate::entities::arming::{self, ArmingState, Command, Delays};
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::link::LinkBoard;
use crate::entities::session::{self, Role};
use crate::shared::infra::db::Db;
use crate::shared::infra::metrics::Metrics;
use crate::shared::infra::streams::StreamControl;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::text::Text;
use crate::shared::lib::time::now_ms;

/// Turns the guard on: the exit delay starts, and the streams with it. A camera whose RTSP port didn't answer the
/// last check stops the arming with a warning, unless you confirm: then the guard starts without it.
pub struct Arm {
    db: Db,
    delays: Delays,
    streams: Arc<dyn StreamControl>,
    board: Arc<LinkBoard>,
    metrics: Arc<Metrics>,
}

impl Arm {
    pub fn new(db: Db, delays: Delays, streams: Arc<dyn StreamControl>, board: Arc<LinkBoard>, metrics: Arc<Metrics>) -> Self {
        Self { db, delays, streams, board, metrics }
    }

    /// Only an admin arms.
    pub async fn run(&self, actor: Actor, role: Role, confirmed: bool) -> Result<ArmingState, AppError> {
        session::require_admin(role)?;
        let offline: Vec<String> =
            self.board.read().cameras.into_iter().filter(|camera| camera.rtsp_up == Some(false)).map(|camera| camera.name).collect();
        if !offline.is_empty() && !confirmed {
            let names = offline.join(", ");
            let one = offline.len() == 1;
            return Err(AppError::Refused(Text::new(
                format!("no link to {names}: confirm to arm without {}", if one { "it" } else { "them" }),
                format!("no hay conexión con {names}: confirma para activar sin {}", if one { "ella" } else { "ellas" }),
                format!("нет связи с {names}: подтвердите, чтобы поставить на охрану без {}", if one { "неё" } else { "них" }),
            )));
        }
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        let next = arming::next(&state, &Command::Arm, now, &self.delays).map_err(AppError::Refused)?;
        let next = next.ok_or_else(|| AppError::Refused(Text::new("nothing to arm", "nada que activar", "ставить на охрану нечего")))?;
        arming::update(&mut tx, &next).await?;
        let entry = AuditEntry {
            at: now,
            actor,
            action: "arm",
            from_mode: Some(state.mode.as_str()),
            to_mode: Some(next.mode.as_str()),
            detail: (!offline.is_empty()).then(|| format!("confirmed without {}", offline.join(", "))),
        };
        audit::create(&mut tx, &entry).await?;
        tx.commit().await?;
        let (from, to) = (state, next);
        self.metrics.add_transition(from.mode.as_str(), to.mode.as_str());
        tracing::info!(actor = actor.as_str(), mode = to.mode.as_str(), without = offline.join(", "), "Armed");
        self.streams.start();
        Ok(to)
    }
}
