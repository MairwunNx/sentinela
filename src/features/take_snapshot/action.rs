use std::sync::Arc;

use crate::entities::audit::{self, Actor, AuditEntry};
use crate::entities::camera::{self, Camera};
use crate::shared::infra::db::Db;
use crate::shared::infra::go2rtc::Go2rtc;
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// A still picture of a camera, through go2rtc, in any mode. The journal notes who looked and from where.
pub struct TakeSnapshot {
    db: Db,
    cameras: Vec<Camera>,
    go2rtc: Option<Arc<Go2rtc>>,
}

impl TakeSnapshot {
    pub fn new(db: Db, cameras: Vec<Camera>, go2rtc: Option<Arc<Go2rtc>>) -> Self {
        Self { db, cameras, go2rtc }
    }

    /// A JPEG of the main stream, or of the substream with `sub`. `user` is who asked on that channel: a Telegram ID
    /// for the bot and the web app.
    pub async fn run(&self, actor: Actor, user: &str, name: &str, sub: bool) -> Result<Vec<u8>, AppError> {
        let go2rtc = self.go2rtc.as_ref().ok_or_else(|| AppError::Upstream("no go2rtc.url in the config".into()))?;
        let now = now_ms();
        let mut tx = self.db.begin().await?;
        let stream = camera::stream_to_watch(&self.cameras, name, sub)?;
        let detail = Some(format!("{stream}, user {user}"));
        audit::create(&mut tx, &AuditEntry { at: now, actor, action: "snapshot", from_mode: None, to_mode: None, detail }).await?;
        tx.commit().await?;
        go2rtc.frame(&stream).await.map_err(AppError::Upstream)
    }
}
