use super::super::payload::{Facts, Source};
use super::super::wire::WORKSPACE_RETIRE_BYTES;
use super::receipt::ReceiptState;
use super::MemoryBox;
use crate::storage::maintenance::collection::candidate::terminal::path::WorkspaceParentPath;
use crate::storage::maintenance::lifecycle::{
    controls::WorkspaceOriginScope, origin::WorkspaceOriginFacts,
};

pub(in crate::storage::maintenance::collection::candidate::terminal::output) struct Retirement {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) scope:
        WorkspaceOriginScope,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) parent:
        MemoryBox<WorkspaceParentPath>,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) origin:
        WorkspaceOriginFacts,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) source: Source,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) receipt:
        ReceiptState,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) payload: Facts,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) stage: u8,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) frame:
        [u8; WORKSPACE_RETIRE_BYTES],
}
