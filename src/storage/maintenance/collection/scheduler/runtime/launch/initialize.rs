use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::super::super::worker;

use super::super::super::{DriverError, MaintenanceAdmission, MaintenanceDriver};
use super::super::{MaintenanceRuntime, StartError};
use super::{budget, shared, LaunchOptions};

impl<A: MaintenanceAdmission> MaintenanceRuntime<A> {
    pub(super) fn start_with_options<D, F>(
        memory: CleanupMemory,
        admission: A,
        factory: F,
        options: LaunchOptions,
    ) -> Result<Self, StartError>
    where
        D: MaintenanceDriver,
        F: FnOnce(&CleanupMemory) -> Result<D, DriverError> + Send + 'static,
    {
        let reservation = budget::reserve::<A, D, F>(&memory)?;
        let handle = shared::allocate(memory, admission, options, reservation);
        let thread =
            worker::start_driver(&handle.shared, factory).map_err(|_| StartError::SpawnFailed)?;
        Ok(Self {
            handle,
            thread: Some(thread),
        })
    }
}
