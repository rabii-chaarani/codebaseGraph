use super::{insert_watch_file_state, WatchFileSnapshot};
use std::fs;
use std::path::Path;

pub(super) fn watch_file_snapshot_inner(
    directory: &Path,
    snapshot: &mut WatchFileSnapshot,
    should_scan_dir: &dyn Fn(&Path) -> bool,
    relevant_path: &dyn Fn(&Path) -> Option<String>,
) -> Result<(), String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("failed to read directory {}: {error}", directory.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if path.is_dir() {
            if should_scan_dir(&path) {
                watch_file_snapshot_inner(&path, snapshot, should_scan_dir, relevant_path)?;
            }
        } else if path.is_file() {
            if let Some(relative_path) = relevant_path(&path) {
                insert_watch_file_state(&path, relative_path, snapshot);
            }
        }
    }
    Ok(())
}
