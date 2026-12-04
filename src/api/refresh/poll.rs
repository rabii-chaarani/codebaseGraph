use super::schedule::BatchRefresh;
mod coalescing;
mod discovery;

#[cfg(test)]
#[path = "tests/poll_batch.rs"]
mod test_support;
#[cfg(test)]
pub(crate) use test_support::collect_poll_batch;

use coalescing::collect_poll_batch_until;
use discovery::wait_for_changes;

use super::batch::pending::reconciliation_batch;
use super::config::default_reconcile_interval;
use super::filter::WatchEventFilter;
use super::schedule::WatchLoopHooks;
use super::schedule::WatchSchedule;
use super::snapshot::{poll_changes, watch_file_snapshot};
use crate::api::contracts::RefreshLoopConfig;
use std::collections::BTreeSet;
use std::time::Duration;

type PollChanges<'a> = dyn FnMut() -> Result<BTreeSet<String>, String> + 'a;

pub(crate) fn run_poll_watch(
    config: RefreshLoopConfig,
    filter: &WatchEventFilter,
    refresh: &mut BatchRefresh<'_>,
) -> Result<(), String> {
    run_poll_watch_until(
        config,
        filter,
        Some(default_reconcile_interval()),
        WatchLoopHooks::manual(),
        refresh,
    )
}

pub(super) fn run_poll_watch_until(
    config: RefreshLoopConfig,
    filter: &WatchEventFilter,
    reconcile_interval: Option<Duration>,
    hooks: WatchLoopHooks<'_>,
    refresh: &mut BatchRefresh<'_>,
) -> Result<(), String> {
    let mut previous_snapshot = watch_file_snapshot(filter)?;
    let mut poll = || poll_changes(filter, &mut previous_snapshot);
    let mut schedule = WatchSchedule::new(reconcile_interval, config.max_iterations);
    while !(hooks.should_stop)() {
        let batch = collect_poll_batch_until(
            &mut poll,
            config,
            schedule.wake_deadline(),
            hooks.should_stop,
        )?;
        if batch.is_none() && (hooks.should_stop)() {
            break;
        }
        let batch = batch.unwrap_or_else(reconciliation_batch);
        let configuration_changed = filter.configuration.configuration_changed();
        if schedule.refresh(batch, configuration_changed, &hooks, refresh)? {
            break;
        }
    }
    Ok(())
}
