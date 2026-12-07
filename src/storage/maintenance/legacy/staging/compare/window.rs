mod read;
mod span;

use super::{ByteSource, StagingIssue};

pub(super) struct Ascii<'a> {
    source: &'a dyn ByteSource,
    start: u64,
    pub(super) len: u64,
}
