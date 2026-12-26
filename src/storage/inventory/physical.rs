//! Noncreating physical traversal with charged scratch space and no symlink following.

mod leaf;
mod open;
mod path;
mod visitor;

pub(super) use open::root;
pub(super) use path::path;
pub(super) use visitor::rooted;

use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::collection::budget::ResourceLimit;
use std::fs::Metadata;
use std::io;
#[cfg(test)]
use std::path::Path;

pub(super) const MAX_DEPTH: usize = 64;

/// Carries visitor failures across the OS directory callback, whose error
/// type cannot distinguish cancellation from an exhausted cleanup budget.
#[derive(Clone, Copy)]
pub(in crate::storage::inventory) enum Problem {
    Io(io::ErrorKind),
    Limit,
    Cancelled,
}
impl From<io::Error> for Problem {
    fn from(error: io::Error) -> Self {
        // The measurement needs the OS outcome. Dropping the original
        // error keeps the directory callback's failure record fixed-size.
        Self::Io(error.kind())
    }
}
impl From<ResourceLimit> for Problem {
    fn from(_: ResourceLimit) -> Self {
        Self::Limit
    }
}
/// File identity is available only for an object opened without following
/// symlinks. Metadata for an untraversable object can still be observed.
pub(in crate::storage::inventory) struct Entry<'a> {
    #[cfg(test)]
    pub path: &'a Path,
    pub name: &'a [u8],
    pub depth: usize,
    pub metadata: Option<&'a Metadata>,
    pub identity: Option<FileIdentity>,
}

impl From<Problem> for io::Error {
    fn from(problem: Problem) -> Self {
        match problem {
            Problem::Io(kind) => kind.into(),
            Problem::Limit => io::ErrorKind::OutOfMemory.into(),
            Problem::Cancelled => io::ErrorKind::Interrupted.into(),
        }
    }
}
