mod channel;
pub(in crate::api::refresh) mod registration;

use super::resources::{queue::WatchQueue, NativeWatchResources};
use notify::{Event, RecursiveMode, Watcher};
use std::path::PathBuf;

fn listen(
    source_root: PathBuf,
    current_dir: PathBuf,
    callback: impl FnMut(notify::Result<Event>) + Send + 'static,
    messages: WatchQueue,
) -> Result<NativeWatchResources, String> {
    let mut watcher = notify::recommended_watcher(callback)
        .map_err(|error| format!("failed to start filesystem watcher: {error}"))?;
    watcher
        .watch(&source_root, RecursiveMode::Recursive)
        .map_err(|error| format!("failed to watch {}: {error}", source_root.display()))?;
    Ok(NativeWatchResources {
        _watcher: watcher,
        messages,
        source_root,
        current_dir,
    })
}
