use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedLegacyConfirmationSource;

use super::coalescing::MaintenanceScheduler;
use super::{DriverSnapshot, TargetBinding};

mod binding;
mod init;
mod queue;

pub(super) struct Control {
    pub(super) binding: TargetBinding,
    pub(super) generation: u64,
    pub(super) confirmation: bool,
    pub(super) confirmation_source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    pub(super) claimed_source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    pub(super) capturing_source: bool,
    pub(super) source_payloads_parked: bool,
    pub(super) stopping: bool,
    pub(super) scheduler: MaintenanceScheduler,
    pub(super) snapshot: DriverSnapshot,
}
