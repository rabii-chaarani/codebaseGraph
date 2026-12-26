use super::{
    batch::{collection, events::classify_watch_message, WatchChangeBatch},
    filter::WatchEventFilter,
    native::{message::WatchMessage, resources::queue::WatchInput},
};
use std::{
    collections::VecDeque,
    sync::{atomic::AtomicBool, mpsc::Receiver},
    time::Duration,
};

pub(crate) fn collect_watch_batch(
    first: WatchMessage,
    rx: &Receiver<WatchMessage>,
    overflowed: Option<&AtomicBool>,
    queued: &mut VecDeque<WatchMessage>,
    filter: &WatchEventFilter,
    debounce: Duration,
    max_wait: Duration,
) -> Result<Option<WatchChangeBatch>, String> {
    let mut input = WatchInput {
        rx,
        overflowed,
        queued,
    };
    collection::collect_watch_batch(
        classify_watch_message(first, filter)?,
        &mut input,
        &mut |message| classify_watch_message(message, filter),
        debounce,
        max_wait,
    )
}

pub(crate) fn probe_native_watcher(
    source_root: &std::path::Path,
    filter: &WatchEventFilter,
    rx: &Receiver<WatchMessage>,
) -> Result<super::native::probe_events::WatchProbeOutcome, String> {
    super::native::probe::probe_native_watcher(source_root, &filter.paths.current_dir, rx)
}

pub(crate) fn apply_watch_message(
    message: WatchMessage,
    filter: &WatchEventFilter,
    batch: &mut WatchChangeBatch,
) -> Result<(), String> {
    batch.apply_delta(classify_watch_message(message, filter)?);
    Ok(())
}
