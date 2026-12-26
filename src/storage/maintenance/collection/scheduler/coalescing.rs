use std::time::Duration;

mod timing;

pub(super) const DEFAULT_INTERVAL: Duration = Duration::from_secs(60);

/// Pure coalescing clock state. New requests never slide an existing due time.
pub(super) struct MaintenanceScheduler {
    interval: Duration,
    pub(super) next_due: Duration,
    pub(super) pending: u8,
    pub(super) sequence: u64,
}
