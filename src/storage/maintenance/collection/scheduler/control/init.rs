use std::time::Duration;

use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedLegacyConfirmationSource;

use super::super::coalescing::MaintenanceScheduler;
use super::super::{DriverLiveness, DriverSnapshot, TargetBinding};
use super::Control;

impl Control {
    pub(in crate::storage::maintenance::collection::scheduler) fn starting(
        binding: TargetBinding,
        interval: Duration,
        confirmation: bool,
        source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    ) -> Self {
        Self {
            binding,
            generation: 0,
            confirmation,
            confirmation_source: source,
            claimed_source: None,
            capturing_source: false,
            source_payloads_parked: false,
            stopping: false,
            scheduler: MaintenanceScheduler::new(interval),
            snapshot: DriverSnapshot {
                binding,
                generation: 0,
                requested: false,
                pending: true,
                running: false,
                liveness: DriverLiveness::Running,
                last_attempt: None,
                failure: None,
            },
        }
    }
}
