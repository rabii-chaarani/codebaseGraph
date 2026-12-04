use super::PollChanges;
use crate::api::refresh::schedule::deadline_due;
use std::collections::BTreeSet;
use std::thread;
use std::time::Duration;
use std::time::Instant;

pub(super) fn wait_for_changes(
    poll: &mut PollChanges<'_>,
    poll_interval: Duration,
    deadline: Option<Instant>,
    should_stop: &dyn Fn() -> bool,
) -> Result<Option<BTreeSet<String>>, String> {
    while !should_stop() {
        let sleep_for = deadline
            .map(|deadline| deadline.saturating_duration_since(Instant::now()))
            .unwrap_or(poll_interval)
            .min(poll_interval);
        if !sleep_for.is_zero() {
            thread::sleep(sleep_for);
        }
        if should_stop() {
            break;
        }
        let paths = poll()?;
        if !paths.is_empty() {
            return Ok(Some(paths));
        }
        if deadline_due(deadline) {
            break;
        }
    }
    Ok(None)
}
