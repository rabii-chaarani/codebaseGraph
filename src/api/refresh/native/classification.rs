use super::{message::WatchMessage, probe_paths::watch_path_is_under_dir};
use notify::Event;
use std::path::Path;

pub(super) fn classify_message(
    result: notify::Result<Event>,
    source_root: &Path,
    current_dir: &Path,
    probe_dir: &Path,
    relevant_paths: &dyn Fn(&Event) -> bool,
    on_change: &dyn Fn(),
) -> Option<WatchMessage> {
    let event = match result {
        Ok(event) => event,
        Err(error) => return Some(WatchMessage::Error(error.to_string())),
    };
    let probe_event = event
        .paths
        .iter()
        .any(|path| watch_path_is_under_dir(path, probe_dir, source_root, current_dir));
    let relevant = event.need_rescan() || probe_event || relevant_paths(&event);
    if !relevant {
        return None;
    }
    if !probe_event {
        on_change();
    }
    Some(WatchMessage::Event(event))
}
