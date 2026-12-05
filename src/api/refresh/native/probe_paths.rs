use crate::api::refresh::filter::paths::normalize_watch_path;
use notify::Event;
use std::path::Path;
use std::path::PathBuf;

pub(super) fn watch_probe_dir(source_root: &Path) -> PathBuf {
    source_root.join(".codebaseGraph").join("watch-probe")
}

pub(super) fn watch_event_is_under_dir(
    event: &Event,
    directory: &Path,
    source_root: &Path,
    current_dir: &Path,
) -> bool {
    !event.paths.is_empty()
        && event
            .paths
            .iter()
            .all(|path| watch_path_is_under_dir(path, directory, source_root, current_dir))
}

pub(super) fn watch_path_is_under_dir(
    path: &Path,
    directory: &Path,
    source_root: &Path,
    current_dir: &Path,
) -> bool {
    let path = normalize_watch_path(path);
    let directory = normalize_watch_path(directory);
    if path.starts_with(&directory) {
        return true;
    }
    if path.is_relative() {
        return normalize_watch_path(&current_dir.join(&path)).starts_with(&directory)
            || normalize_watch_path(&source_root.join(path)).starts_with(directory);
    }
    false
}
