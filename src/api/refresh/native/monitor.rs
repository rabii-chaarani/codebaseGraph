use super::resources::NativeWatchResources;
use crate::api::contracts::RefreshLoopConfig;
use crate::api::refresh::batch::events::classify_watch_message;
use crate::api::refresh::config::default_reconcile_interval;
use crate::api::refresh::filter::WatchEventFilter;
use crate::api::refresh::schedule::BatchRefresh;
use crate::api::refresh::schedule::WatchLoopHooks;
use crate::api::refresh::schedule::WatchSchedule;
use std::time::Duration;

pub(in crate::api::refresh) fn run_native_watch(
    config: RefreshLoopConfig,
    filter: &WatchEventFilter,
    resources: NativeWatchResources,
    refresh: &mut BatchRefresh<'_>,
) -> Result<(), String> {
    run_native_watch_until(
        config,
        filter,
        resources,
        Some(default_reconcile_interval()),
        WatchLoopHooks::manual(),
        refresh,
    )
}

pub(in crate::api::refresh) fn run_native_watch_until(
    config: RefreshLoopConfig,
    filter: &WatchEventFilter,
    mut resources: NativeWatchResources,
    reconcile_interval: Option<Duration>,
    hooks: WatchLoopHooks<'_>,
    refresh: &mut BatchRefresh<'_>,
) -> Result<(), String> {
    let mut schedule = WatchSchedule::new(reconcile_interval, config.max_iterations);
    while !(hooks.should_stop)() {
        let Some(batch) = resources.next_batch(
            config,
            schedule.wake_deadline(),
            hooks.should_stop,
            &mut |message| classify_watch_message(message, filter),
        )?
        else {
            continue;
        };
        if schedule.refresh(
            batch,
            filter.configuration.configuration_changed(),
            &hooks,
            refresh,
        )? {
            break;
        }
    }
    Ok(())
}
