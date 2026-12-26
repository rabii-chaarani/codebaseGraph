mod from;

use crate::storage::maintenance::collection::budget::ResourceLimit;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StagingIssue {
    Resource(ResourceLimit),
    Io(io::ErrorKind),
    Unknown,
    Changed,
    Cancelled,
}
