mod conversion;

use crate::storage::maintenance_budget::ResourceLimit;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReferenceIssue {
    ResourceLimit(ResourceLimit),
    Io(io::ErrorKind),
    Unknown,
    Stale,
    Cancelled,
}
