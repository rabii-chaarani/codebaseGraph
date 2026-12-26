use crate::api::refresh::{filter::WatchEventFilter, native::message::WatchMessage};
use notify::Event;
use std::collections::BTreeSet;

#[derive(Default)]
pub(in crate::api::refresh) struct WatchDelta {
    pub(super) paths: BTreeSet<String>,
    pub(super) event_count: usize,
    pub(super) filtered_count: usize,
    pub(super) configuration_changed: bool,
    pub(super) full_rescan: bool,
}

pub(in crate::api::refresh) type WatchClassifier<'a> =
    dyn FnMut(WatchMessage) -> Result<WatchDelta, String> + 'a;

pub(in crate::api::refresh) fn classify_watch_message(
    message: WatchMessage,
    filter: &WatchEventFilter,
) -> Result<WatchDelta, String> {
    match message {
        WatchMessage::Event(event) => Ok(classify_watch_event(&event, filter)),
        WatchMessage::Error(error) => Err(format!("filesystem watcher error: {error}")),
    }
}

fn classify_watch_event(event: &Event, filter: &WatchEventFilter) -> WatchDelta {
    let configuration_changed = event.paths.iter().any(|path| {
        filter
            .configuration
            .is_configuration_path(path, &filter.paths.current_dir)
    });
    if event.need_rescan() {
        return WatchDelta {
            event_count: 1,
            configuration_changed,
            full_rescan: true,
            ..WatchDelta::default()
        };
    }
    let directory_rescans = filter.directory_rescan_path_count(event);
    let paths = filter.relevant_paths(event);
    let filtered_count = event
        .paths
        .len()
        .saturating_sub(paths.len())
        .saturating_sub(directory_rescans);
    WatchDelta {
        event_count: usize::from(!paths.is_empty() || directory_rescans > 0),
        paths,
        filtered_count,
        configuration_changed,
        full_rescan: directory_rescans > 0 || configuration_changed,
    }
}
