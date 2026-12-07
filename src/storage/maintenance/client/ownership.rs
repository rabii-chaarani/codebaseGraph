use std::sync::Arc;

use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::collection::scheduler::MaintenanceHandle;

use super::{AccountedMaintenanceTarget, MaintenanceClient, MaintenanceObserver};

impl<A> Clone for MaintenanceClient<A> {
    fn clone(&self) -> Self {
        Self {
            handle: self.handle.clone(),
            observer: self.observer.clone(),
            memory: self.memory.clone(),
            target: Arc::clone(&self.target),
        }
    }
}
impl<A> std::fmt::Debug for MaintenanceClient<A> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MaintenanceClient")
            .finish_non_exhaustive()
    }
}

impl<A> MaintenanceClient<A> {
    pub(in crate::storage::maintenance) fn new(
        handle: MaintenanceHandle<A>,
        observer: MaintenanceObserver,
        memory: CleanupMemory,
        target: Arc<AccountedMaintenanceTarget>,
    ) -> Self {
        Self {
            handle,
            observer,
            memory,
            target,
        }
    }
}
