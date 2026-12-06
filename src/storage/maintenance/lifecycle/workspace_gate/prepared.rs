use crate::storage::locks::{FixedControlScratch, FixedFileStamp};
use crate::storage::maintenance::lifecycle::admission::PreparedScopedInvalidation;
use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::record::spec::RemovalSpec;
use super::transport::Transport;

mod access;
pub(super) mod placement;

pub(crate) struct PreparedWorkspaceRemoval {
    pub(super) paths: placement::Paths,
    pub(super) gate_stamp: FixedFileStamp,
    pub(super) spec: RemovalSpec,
    pub(super) transport: MemoryBox<Transport>,
    pub(super) initial: bool,
    pub(super) usable: bool,
    pub(super) observed: [Option<FixedFileStamp>; 16],
    pub(super) present_now: u16,
    pub(super) root_was_present: bool,
    pub(super) epoch: MemoryBox<PreparedScopedInvalidation>,
    pub(super) scratch: MemoryBox<FixedControlScratch>,
    pub(super) visit: ReservedBytes,
    pub(super) _pins: placement::Pins,
    pub(super) _memory: MemoryReservation,
}
