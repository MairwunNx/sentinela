//! Recorded segments: a few seconds of one stream each, their place in the upload queue and the bucket, and the
//! chain of hashes per camera.

mod dal;
mod model;

pub use dal::{create, delete, find_by_path, from_row, set_uploaded};
pub use model::{MIGRATIONS, NewSegment, Segment, Stream};
