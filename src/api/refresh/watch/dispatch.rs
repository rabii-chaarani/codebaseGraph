use super::{auto_backend::start_manual_native, observation::refresh_watch_batch};
use crate::api::contracts::RefreshWatchConfig;
use crate::api::contracts::RefreshWatchObserver;
use crate::api::refresh::execution::RefreshExecutionPlan;
use crate::api::refresh::filter::WatchEventFilter;
use crate::api::refresh::native::listener::registration::start_native_watcher;
use crate::api::refresh::native::monitor::run_native_watch;
use crate::api::refresh::poll::run_poll_watch;
use std::sync::Arc;

pub(super) fn watch_changes(
    config: RefreshWatchConfig,
    filter: &Arc<WatchEventFilter>,
    execution: &RefreshExecutionPlan,
    observer: &mut impl RefreshWatchObserver,
    after_attempt: &mut impl FnMut(),
) -> Result<(), String> {
    if let Some(resources) = start_manual_native(
        config.backend,
        || start_native_watcher(Arc::clone(filter), || {}),
        observer,
    )? {
        return run_native_watch(config.loop_config, filter, resources, &mut |batch| {
            refresh_watch_batch(observer, "native", execution, batch, after_attempt)
        });
    }
    run_poll_watch(config.loop_config, filter, &mut |batch| {
        refresh_watch_batch(observer, "poll", execution, batch, after_attempt)
    })
}
