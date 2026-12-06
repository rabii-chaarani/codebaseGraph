use crate::storage::locks::FixedFileStamp;
use std::path::PathBuf;

mod access;
mod check;
mod observe;
mod recheck;
mod transport;

#[derive(Clone, Copy)]
#[repr(usize)]
pub(in super::super) enum Entry {
    Scope,
    Owner,
    Writers,
    Publisher,
    Selector,
    Data0,
    Data1,
    Barrier,
    Journal,
    Domain,
    Parent,
}

const ENTRIES: [(Entry, &str); 11] = [
    (Entry::Scope, ".workspace.binding"),
    (Entry::Owner, "lease.lock"),
    (Entry::Writers, ".workspace-writers.lock"),
    (Entry::Publisher, ".publication.binding"),
    (Entry::Selector, ".publication.selector"),
    (Entry::Data0, ".publication.data0"),
    (Entry::Data1, ".publication.data1"),
    (Entry::Barrier, "cleanup-barrier.json"),
    (Entry::Journal, "journal.json"),
    (Entry::Domain, ".workspace.domain.json"),
    (Entry::Parent, ".workspace.parent.json"),
];

/// Paths and observed file stamps are retained together so a missing optional
/// control must remain missing until the terminal callback can run.
pub(super) struct FrameFiles {
    paths: [PathBuf; ENTRIES.len()],
    stamps: [Option<FixedFileStamp>; ENTRIES.len()],
}
