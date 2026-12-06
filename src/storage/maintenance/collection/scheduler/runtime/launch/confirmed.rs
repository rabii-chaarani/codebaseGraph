use crate::storage::maintenance::lifecycle::admission::PreparedLegacyConfirmationSource;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::super::{DriverError, MaintenanceAdmission, MaintenanceDriver, TargetBinding};
use super::super::{MaintenanceRuntime, StartError};
use super::LaunchOptions;

impl<A: MaintenanceAdmission> MaintenanceRuntime<A> {
    pub(crate) fn start_with_confirmation<D, F>(
        memory: CleanupMemory,
        binding: TargetBinding,
        admission: A,
        factory: F,
        confirmation: bool,
        source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    ) -> Result<Self, StartError>
    where
        D: MaintenanceDriver,
        F: FnOnce(&CleanupMemory) -> Result<D, DriverError> + Send + 'static,
    {
        Self::start_with_options(
            memory,
            admission,
            factory,
            LaunchOptions::confirmed(binding, confirmation, source),
        )
    }
}
