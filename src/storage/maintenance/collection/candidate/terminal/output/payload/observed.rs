use super::Source;
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
use std::fs::File;

pub(in crate::storage::maintenance::collection::candidate::terminal::output) struct Observed {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) origin:
        WorkspaceOriginFacts,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) source: Source,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) facts: Facts,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) held: Option<File>,
}
#[derive(Default)]
pub(in crate::storage::maintenance::collection::candidate::terminal::output) struct Facts {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) stamp:
        Option<FixedFileStamp>,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) length: u64,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) digest: [u8; 32],
}
