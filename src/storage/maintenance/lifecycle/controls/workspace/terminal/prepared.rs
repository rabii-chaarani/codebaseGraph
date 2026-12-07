use super::frame::TerminalScopeFrame;
use crate::storage::locks::{FixedControlScratch, FixedFileStamp};
use crate::storage::maintenance::collection::budget::MemoryReservation;
use crate::storage::maintenance::lifecycle::admission::PreparedScopedInvalidation;
use std::path::PathBuf;

/// Advisory local workspace seal. Bulk candidate/reference work remains with
/// the caller. This value owns the pinned workspace, an optional parent proof,
/// and the precharged storage for their fixed control rechecks.
pub(crate) struct PreparedTerminalWorkspace {
    pub(super) frame: TerminalScopeFrame,
    pub(super) barrier: Option<TerminalScopeFrame>,
    pub(super) gate: PathBuf,
    pub(super) gate_stamp: FixedFileStamp,
    pub(super) epoch: PreparedScopedInvalidation,
    pub(super) scratch: FixedControlScratch,
    pub(super) _memory: MemoryReservation,
}
