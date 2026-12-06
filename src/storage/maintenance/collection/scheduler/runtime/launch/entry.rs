use std::time::Duration;

use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::super::super::coalescing::DEFAULT_INTERVAL;
use super::super::super::{DriverError, MaintenanceAdmission, MaintenanceDriver, TargetBinding};
use super::super::{MaintenanceRuntime, StartError};
use super::LaunchOptions;

impl<A: MaintenanceAdmission> MaintenanceRuntime<A> {
    /// The caller creates ONE account before any dynamic binding/factory data.
    /// Captured owned buffers must already retain reservations on this account;
    /// external infrastructure (dispatcher/fixture channels) is not cleanup data.
    /// Driver allocations must use this same account; it is never replaced.
    pub(crate) fn start<D, F>(
        memory: CleanupMemory,
        binding: TargetBinding,
        admission: A,
        factory: F,
    ) -> Result<Self, StartError>
    where
        D: MaintenanceDriver,
        F: FnOnce(&CleanupMemory) -> Result<D, DriverError> + Send + 'static,
    {
        Self::start_with_interval(memory, binding, admission, factory, DEFAULT_INTERVAL)
    }

    pub(in crate::storage::maintenance::collection::scheduler) fn start_with_interval<D, F>(
        memory: CleanupMemory,
        binding: TargetBinding,
        admission: A,
        factory: F,
        interval: Duration,
    ) -> Result<Self, StartError>
    where
        D: MaintenanceDriver,
        F: FnOnce(&CleanupMemory) -> Result<D, DriverError> + Send + 'static,
    {
        Self::start_with_options(
            memory,
            admission,
            factory,
            LaunchOptions {
                binding,
                interval,
                confirmation: false,
                source: None,
            },
        )
    }
}
