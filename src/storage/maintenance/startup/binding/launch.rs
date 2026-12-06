use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::collection::scheduler::DriverError,
    crate::storage::maintenance::collection::scheduler::MaintenanceAdmission,
    crate::storage::maintenance::collection::scheduler::MaintenanceDriver,
    crate::storage::maintenance::collection::scheduler::MaintenanceRuntime,
};

use super::StartupBinding;

impl StartupBinding {
    pub(in crate::storage::maintenance::startup) fn start<A, D, F>(
        self,
        memory: CleanupMemory,
        admission: A,
        factory: F,
    ) -> Result<MaintenanceRuntime<A>, DriverError>
    where
        A: MaintenanceAdmission,
        D: MaintenanceDriver,
        F: FnOnce(&CleanupMemory) -> Result<D, DriverError> + Send + 'static,
    {
        if self.source.is_some() {
            MaintenanceRuntime::start_with_confirmation(
                memory,
                self.binding,
                admission,
                factory,
                true,
                self.source,
            )
        } else {
            MaintenanceRuntime::start(memory, self.binding, admission, factory)
        }
        .map_err(|_| DriverError::ResourceLimit)
    }
}
