//! Recorded segments: a few seconds of one stream each, their place in the upload queue and the bucket, and the
//! chain of hashes per camera. What they take in all lives in memory on the [UsageBoard].

mod dal;
mod lib;
mod model;
mod usage;

pub use dal::{create, delete, find, find_by_path, from_row, set_uploaded};
pub use lib::clip::{ClipError, Clipper, MAX_CLIP_BYTES};
pub use lib::queries::{for_clip, of_stream, pin, pin_camera};
pub use model::{MIGRATIONS, NewSegment, Segment, Stream};
pub use usage::{Usage, UsageBoard};
