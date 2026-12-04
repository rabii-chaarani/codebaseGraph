use super::{wait_for_changes, PollChanges};
use crate::api::contracts::RefreshLoopConfig;
use crate::api::refresh::batch::window::open_window;
use crate::api::refresh::batch::window::{remaining_wait, BatchWindow};
use crate::api::refresh::batch::WatchChangeBatch;
use crate::api::refresh::filter::model::is_config_path;
use std::thread;
use std::time::Instant;

fn extend_poll_batch(
    poll: &mut PollChanges<'_>,
    config: RefreshLoopConfig,
    should_stop: &dyn Fn() -> bool,
    mut window: BatchWindow,
    mut batch: WatchChangeBatch,
) -> Result<Option<WatchChangeBatch>, String> {
    while !should_stop() {
        let Some(wait) = remaining_wait(&window, Instant::now()) else {
            return Ok(Some(batch));
        };
        thread::sleep(config.poll_interval.min(wait));
        let paths = poll()?;
        if !paths.is_empty() {
            let config_changed = paths.iter().any(|path| is_config_path(path));
            batch.extend_paths(paths);
            if config_changed {
                batch.configuration_changed = true;
                batch.mark_full_rescan();
            }
            batch.event_count += 1;
            window.record_activity(Instant::now());
        }
    }
    Ok(None)
}

pub(super) fn collect_poll_batch_until(
    poll: &mut PollChanges<'_>,
    config: RefreshLoopConfig,
    deadline: Option<Instant>,
    should_stop: &dyn Fn() -> bool,
) -> Result<Option<WatchChangeBatch>, String> {
    let Some(paths) = wait_for_changes(poll, config.poll_interval, deadline, should_stop)? else {
        return Ok(None);
    };
    let window = open_window(Instant::now(), config.debounce, config.max_wait);
    let mut batch = WatchChangeBatch::default();
    batch.event_count = 1;
    batch.extend_paths(paths);
    if batch.paths.iter().any(|path| is_config_path(path)) {
        batch.configuration_changed = true;
        batch.mark_full_rescan();
    }
    extend_poll_batch(poll, config, should_stop, window, batch)
}
