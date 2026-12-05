mod dispatch;
mod pending;
mod readiness;

use super::batch::WatchChangeBatch;
use std::time::Duration;
use std::time::Instant;

pub(super) type BatchRefresh<'a> = dyn FnMut(&WatchChangeBatch) -> Result<bool, String> + 'a;

pub(super) struct WatchLoopHooks<'a> {
    pub(super) should_stop: &'a dyn Fn() -> bool,
    pub(super) restart_on_config: bool,
    pub(super) before_refresh: &'a dyn Fn(&WatchChangeBatch),
    pub(super) retry_delay: &'a dyn Fn() -> Duration,
}

struct PendingWatchRefresh {
    batch: WatchChangeBatch,
    retry_at: Instant,
}

pub(super) struct WatchSchedule {
    pending: Option<PendingWatchRefresh>,
    reconcile_interval: Option<Duration>,
    next_reconciliation: Option<Instant>,
    completed: usize,
    max_iterations: Option<usize>,
}

pub(super) fn deadline_due(deadline: Option<Instant>) -> bool {
    deadline.is_some_and(|deadline| Instant::now() >= deadline)
}

#[cfg(test)]
#[path = "tests/schedule.rs"]
mod tests;

impl WatchLoopHooks<'static> {
    pub(super) fn manual() -> Self {
        Self {
            should_stop: &|| false,
            restart_on_config: false,
            before_refresh: &|_| {},
            retry_delay: &|| Duration::from_secs(1),
        }
    }
}
