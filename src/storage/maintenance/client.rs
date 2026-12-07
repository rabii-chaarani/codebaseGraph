use std::sync::Arc;

use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::collection::scheduler::MaintenanceHandle;

use super::observer::MaintenanceObserver;
use super::target::AccountedMaintenanceTarget;

mod confirmation;
mod ownership;
mod projection;
mod request;

pub(crate) struct MaintenanceClient<A> {
    handle: MaintenanceHandle<A>,
    observer: MaintenanceObserver,
    memory: CleanupMemory,
    target: Arc<AccountedMaintenanceTarget>,
}
