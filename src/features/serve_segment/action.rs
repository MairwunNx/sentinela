use crate::entities::segment::{self, ClipError, Clipper};
use crate::shared::infra::db::Db;
use crate::shared::lib::crypto::sha256_hex;
use crate::shared::lib::errors::AppError;

/// Which bytes of a segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// What a player needs in front: the stream's `ftyp` and `moov`.
    Init,
    /// The segment's own fragments, checked against their SHA-256.
    Media,
}

/// One recorded piece for the archive's player: the segment or its init, from the upload queue or the bucket. A
/// segment that no longer matches its SHA-256 is refused, as a clip would be.
pub struct ServeSegment {
    db: Db,
    clipper: Clipper,
}

impl ServeSegment {
    pub fn new(db: Db, clipper: Clipper) -> Self {
        Self { db, clipper }
    }

    pub async fn run(&self, id: i64, part: Part) -> Result<Vec<u8>, AppError> {
        let mut tx = self.db.begin().await?;
        let found = segment::find(&mut tx, id).await?;
        tx.commit().await?;
        let segment = found.ok_or_else(|| AppError::NotFound(format!("no segment {id}: the budget or the ring buffer took it")))?;
        let key = match part {
            Part::Init => segment.init_path.clone().ok_or_else(|| AppError::NotFound(format!("segment {id} has no init")))?,
            Part::Media => segment.path.clone(),
        };
        let bytes = self.clipper.read(&key).await.map_err(|error| match error {
            ClipError::Missing(why) => AppError::NotFound(why),
            ClipError::Tampered(why) => AppError::Conflict(why),
            ClipError::TooLarge => AppError::InvalidInput("too large".into()),
            ClipError::Failed(why) => AppError::Upstream(why),
        })?;
        if part == Part::Media && sha256_hex(&bytes) != segment.sha256 {
            tracing::error!(path = segment.path, "A segment doesn't match its SHA-256");
            return Err(AppError::Conflict(format!("{} doesn't match its SHA-256 in the index", segment.path)));
        }
        Ok(bytes)
    }
}
