use crate::storage::maintenance::{
    collection::budget::{CleanupMemory, MemoryBox},
    lifecycle::admission::PreparedLegacyConfirmationSource,
};

use super::super::super as scheduler;
use super::super::{MaintenanceRuntime, StartError};
use super::LaunchOptions;

impl<A: scheduler::MaintenanceAdmission> MaintenanceRuntime<A> {
    pub(crate) fn start_with_confirmation<D, F>(
        memory: CleanupMemory,
        binding: scheduler::TargetBinding,
        admission: A,
        factory: F,
        confirmation: bool,
        source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    ) -> Result<Self, StartError>
    where
        D: scheduler::MaintenanceDriver,
        F: FnOnce(&CleanupMemory) -> Result<D, scheduler::DriverError> + Send + 'static,
    {
        Self::start_with_options(
            memory,
            admission,
            factory,
            LaunchOptions::confirmed(binding, confirmation, source),
        )
    }
}
