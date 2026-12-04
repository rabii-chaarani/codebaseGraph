use super::window::{remaining_wait, BatchWindow};
use crate::api::refresh::native::{message::WatchMessage, resources::queue::WatchInput};
use std::time::Instant;

pub(super) fn extend_batch(
    input: &mut WatchInput<'_>,
    mut window: BatchWindow,
    mut apply: impl FnMut(WatchMessage) -> Result<bool, String>,
) -> Result<(), String> {
    while let Some(timeout) = remaining_wait(&window, Instant::now()) {
        let Some(message) = input.read(timeout)? else {
            break;
        };
        if apply(message)? {
            window.record_activity(Instant::now());
        }
    }
    Ok(())
}
