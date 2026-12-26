mod conversion;

use crate::storage::maintenance::collection::budget::ResourceLimit;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReferenceIssue {
    ResourceLimit(ResourceLimit),
    Io(io::ErrorKind),
    Unknown,
    Stale,
    Cancelled,
}
