use std::sync::Arc;

use crate::entities::arming;
use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::camera::{self, Camera};
use crate::entities::session::SignedIn;
use crate::shared::infra::db::Db;
use crate::shared::infra::go2rtc::{Go2rtc, Live};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// Opens a camera's live video in go2rtc for a signed-in person, while the home is guarded. The journal notes who
/// watched.
pub struct WatchLive {
    db: Db,
    cameras: Vec<Camera>,
    go2rtc: Option<Arc<Go2rtc>>,
}

impl WatchLive {
    pub fn new(db: Db, cameras: Vec<Camera>, go2rtc: Option<Arc<Go2rtc>>) -> Self {
        Self { db, cameras, go2rtc }
    }

    /// The main stream, or the substream with `sub`, which a phone on a slow link prefers.
    pub async fn run(&self, signed_in: &SignedIn, name: &str, sub: bool) -> Result<Live, AppError> {
        let go2rtc = self.go2rtc.as_ref().ok_or_else(|| AppError::Upstream("no go2rtc.url in the config".into()))?;
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let state = arming::read(&mut tx).await?;
        let stream = camera::stream_to_watch(&self.cameras, name, sub, state.mode.guards())?;
        let detail = Some(format!("{stream}, user {}", signed_in.user_id));
        audit::create(&mut tx, &AuditEntry { at: now, actor: Actor::Web, action: "live", from_mode: None, to_mode: None, detail }).await?;
        tx.commit().await?;
        let live = go2rtc.live(&stream).await.map_err(AppError::Upstream)?;
        tracing::info!(user_id = signed_in.user_id, stream, "Live video opened");
        Ok(live)
    }
}
