mod input;
pub(in crate::api::refresh) mod queue;

use queue::WatchQueue;
use std::path::PathBuf;

pub(in crate::api::refresh) struct NativeWatchResources {
    pub(super) _watcher: notify::RecommendedWatcher,
    pub(super) source_root: PathBuf,
    pub(super) current_dir: PathBuf,
    pub(super) messages: WatchQueue,
}
