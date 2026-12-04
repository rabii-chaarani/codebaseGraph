use super::coalescing::collect_poll_batch_until;
use crate::api::{
    contracts::RefreshLoopConfig,
    refresh::{
        batch::WatchChangeBatch,
        filter::WatchEventFilter,
        snapshot::{poll_changes, WatchFileSnapshot},
    },
};
use std::time::Duration;

#[cfg(test)]
pub(crate) fn collect_poll_batch(
    filter: &WatchEventFilter,
    previous_snapshot: &mut WatchFileSnapshot,
    poll_interval: Duration,
    debounce: Duration,
    max_wait: Duration,
) -> Result<WatchChangeBatch, String> {
    let config = RefreshLoopConfig {
        poll_interval,
        debounce,
        max_wait,
        max_iterations: None,
    };
    let mut poll = || poll_changes(filter, previous_snapshot);
    collect_poll_batch_until(&mut poll, config, None, &|| false)?
        .ok_or_else(|| "polling ended before a change batch was collected".to_string())
}
