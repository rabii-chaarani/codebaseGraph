use super::{channel::event_channel, listen};
use crate::api::refresh::filter::event_kind::watch_event_refreshes;
use crate::api::refresh::{
    filter::WatchEventFilter,
    native::{
        classification::classify_message, probe_paths::watch_probe_dir,
        resources::NativeWatchResources,
    },
};
use std::sync::Arc;

pub(in crate::api::refresh) fn start_native_watcher(
    filter: Arc<WatchEventFilter>,
    on_change: impl Fn() + Send + 'static,
) -> Result<NativeWatchResources, String> {
    let source_root = filter.paths.source_root.clone();
    let current_dir = filter.paths.current_dir.clone();
    let probe_dir = watch_probe_dir(&source_root);
    let (callback, messages) = event_channel(move |result| {
        let paths = &filter.paths;
        classify_message(
            result,
            &paths.source_root,
            &paths.current_dir,
            &probe_dir,
            &|event| {
                watch_event_refreshes(event)
                    && event.paths.iter().any(|path| {
                        filter.relevant_path(path).is_some() || filter.directory_change_path(path)
                    })
            },
            &on_change,
        )
    });
    listen(source_root, current_dir, callback, messages)
}
