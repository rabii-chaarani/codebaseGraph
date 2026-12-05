use std::time::Duration;
use std::time::Instant;

impl BatchWindow {
    pub(in crate::api::refresh) fn record_activity(&mut self, now: Instant) {
        self.last_relevant = now;
    }
}

pub(in crate::api::refresh) struct BatchWindow {
    started: Instant,
    last_relevant: Instant,
    debounce: Duration,
    max_wait: Duration,
}

pub(in crate::api::refresh) fn open_window(
    started: Instant,
    debounce: Duration,
    max_wait: Duration,
) -> BatchWindow {
    BatchWindow {
        started,
        last_relevant: started,
        debounce,
        max_wait,
    }
}

pub(in crate::api::refresh) fn remaining_wait(
    window: &BatchWindow,
    now: Instant,
) -> Option<Duration> {
    let remaining = window
        .max_wait
        .saturating_sub(now.duration_since(window.started));
    let quiet = window
        .debounce
        .saturating_sub(now.duration_since(window.last_relevant));
    let wait = remaining.min(quiet);
    (!wait.is_zero()).then_some(wait)
}
