mod access;
pub(super) mod clock;
mod control;
mod leadership;
mod progress;
mod waiting;

use super::status::RefreshStatus;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::sync::Mutex;

pub(super) type RefreshMaintenance =
    crate::storage::maintenance::MaintenanceClient<Arc<crate::coordinator::ExecutionDispatcher>>;

#[derive(Debug)]
pub(crate) struct RefreshState {
    status: Mutex<RefreshStatus>,
    cancellation: RefreshCancellation,
    maintenance: Mutex<Option<RefreshMaintenance>>,
}

/// Explicit control is independent of retained Core/status Arc clones.
#[derive(Clone, Debug, Default)]
pub(crate) struct RefreshCancellation {
    stop: Arc<AtomicBool>,
}
