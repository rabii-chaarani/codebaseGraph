use super::{
    events::{WatchClassifier, WatchDelta},
    stream::extend_batch,
    window::open_window,
    WatchChangeBatch,
};
use crate::api::refresh::native::resources::queue::WatchInput;
use std::time::{Duration, Instant};

pub(in crate::api::refresh) fn collect_watch_batch(
    first: WatchDelta,
    input: &mut WatchInput<'_>,
    classify: &mut WatchClassifier<'_>,
    debounce: Duration,
    max_wait: Duration,
) -> Result<Option<WatchChangeBatch>, String> {
    let mut batch = WatchChangeBatch::default();
    batch.apply_delta(first);
    if input.take_overflow() {
        batch.mark_overflow();
    }
    if !batch.has_changes() {
        return Ok(None);
    }
    let window = open_window(Instant::now(), debounce, max_wait);
    extend_batch(input, window, |message| {
        let before = (batch.paths.len(), batch.event_count);
        batch.apply_delta(classify(message)?);
        Ok(before != (batch.paths.len(), batch.event_count))
    })?;
    if input.take_overflow() {
        batch.mark_overflow();
    }
    Ok(Some(batch))
}
