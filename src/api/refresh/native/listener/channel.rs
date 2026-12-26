use crate::api::refresh::native::message::WatchMessage;
use crate::api::refresh::native::resources::queue::WatchQueue;
use notify::Event;
use std::collections::VecDeque;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc,
};

pub(super) fn event_channel(
    classify: impl Fn(notify::Result<Event>) -> Option<WatchMessage> + Send + 'static,
) -> (
    impl FnMut(notify::Result<Event>) + Send + 'static,
    WatchQueue,
) {
    let (tx, rx) = mpsc::sync_channel(1);
    let overflowed = Arc::new(AtomicBool::new(false));
    let callback_overflowed = Arc::clone(&overflowed);
    let callback = move |result| {
        if let Some(message) = classify(result) {
            if tx.try_send(message).is_err() {
                callback_overflowed.store(true, Ordering::Release);
            }
        }
    };
    (
        callback,
        WatchQueue {
            rx,
            overflowed,
            queued: VecDeque::new(),
        },
    )
}
