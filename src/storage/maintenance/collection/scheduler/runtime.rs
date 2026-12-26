use std::thread::JoinHandle;

use crate::storage::maintenance::collection::budget::ResourceLimit;

use super::{MaintenanceAdmission, MaintenanceHandle};

mod launch;
mod stop;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StartError {
    ResourceLimit(ResourceLimit),
    SpawnFailed,
}

/// Unique owner of the join handle. Never cloned or captured by its own worker.
pub(crate) struct MaintenanceRuntime<A: MaintenanceAdmission> {
    handle: MaintenanceHandle<A>,
    thread: Option<JoinHandle<()>>,
}
