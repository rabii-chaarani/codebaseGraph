mod walk;

use walk::watch_file_snapshot_inner;

use super::filter::WatchEventFilter;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WatchFileState {
    pub(crate) modified_nanos: u128,
    pub(crate) len: u64,
}

pub(crate) type WatchFileSnapshot = BTreeMap<String, WatchFileState>;

pub(crate) fn watch_file_snapshot(filter: &WatchEventFilter) -> Result<WatchFileSnapshot, String> {
    let mut snapshot = BTreeMap::new();
    watch_file_snapshot_inner(
        &filter.paths.source_root,
        &mut snapshot,
        &|path| should_scan_dir(filter, path),
        &|path| filter.relevant_path(path),
    )?;
    for path in filter.configuration.configuration_paths() {
        if path.is_file() {
            insert_watch_file_state(
                &path,
                filter
                    .configuration
                    .configuration_key(&path, &filter.paths.source_root)
                    .unwrap_or_else(|| path.to_string_lossy().to_string()),
                &mut snapshot,
            );
        }
    }
    Ok(snapshot)
}

fn should_scan_dir(filter: &WatchEventFilter, path: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(&filter.paths.source_root) else {
        return false;
    };
    let relative = relative.to_string_lossy().replace('\\', "/");
    relative.is_empty() || filter.source_selection().should_descend(&relative)
}

fn insert_watch_file_state(path: &Path, key: String, snapshot: &mut WatchFileSnapshot) {
    let Ok(metadata) = fs::metadata(path) else {
        return;
    };
    let modified_nanos = metadata
        .modified()
        .ok()
        .and_then(|modified| {
            modified
                .duration_since(std::time::UNIX_EPOCH)
                .ok()
                .map(|duration| duration.as_nanos())
        })
        .unwrap_or(0);
    snapshot.insert(
        key,
        WatchFileState {
            modified_nanos,
            len: metadata.len(),
        },
    );
}

pub(crate) fn watch_snapshot_diff(
    previous: &WatchFileSnapshot,
    current: &WatchFileSnapshot,
) -> BTreeSet<String> {
    let updated = current
        .iter()
        .filter(|(path, state)| previous.get(*path) != Some(*state));
    let removed = previous.keys().filter(|path| !current.contains_key(*path));
    updated
        .map(|(path, _)| path)
        .chain(removed)
        .cloned()
        .collect()
}

pub(in crate::api::refresh) fn poll_changes(
    filter: &WatchEventFilter,
    previous: &mut WatchFileSnapshot,
) -> Result<BTreeSet<String>, String> {
    let current = watch_file_snapshot(filter)?;
    let changes = watch_snapshot_diff(previous, &current);
    *previous = current;
    Ok(changes)
}
