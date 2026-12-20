//! Recorded segments: a few seconds of one stream each, their place in the upload queue and the bucket, and the
//! chain of hashes per camera. What they take in all lives in memory on the [UsageBoard].

mod dal;
mod model;
mod usage;

pub use dal::{create, delete, find_by_path, from_row, set_uploaded};
pub use model::{MIGRATIONS, NewSegment, Segment, Stream};
pub use usage::{Usage, UsageBoard};
