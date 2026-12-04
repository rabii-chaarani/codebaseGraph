use super::{queue::WatchInput, NativeWatchResources};
use crate::api::refresh::native::message::WatchMessage;
use crate::api::refresh::schedule::deadline_due;
use std::time::Instant;
use std::{
    sync::{
        atomic::Ordering,
        mpsc::{Receiver, RecvTimeoutError},
    },
    time::Duration,
};

impl WatchInput<'_> {
    pub(in crate::api::refresh) fn take_overflow(&self) -> bool {
        self.overflowed
            .is_some_and(|flag| flag.swap(false, Ordering::AcqRel))
    }

    pub(in crate::api::refresh) fn read(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<WatchMessage>, String> {
        if let Some(message) = self.queued.pop_front() {
            return Ok(Some(message));
        }
        read_channel(self.rx, timeout)
    }
}

fn read_channel(
    rx: &Receiver<WatchMessage>,
    timeout: Duration,
) -> Result<Option<WatchMessage>, String> {
    match rx.recv_timeout(timeout) {
        Ok(message) => Ok(Some(message)),
        Err(RecvTimeoutError::Timeout) => Ok(None),
        Err(RecvTimeoutError::Disconnected) => Err("filesystem watcher stopped".to_string()),
    }
}

impl NativeWatchResources {
    pub(in crate::api::refresh::native) fn receive(
        &self,
        deadline: Option<Instant>,
        should_stop: &dyn Fn() -> bool,
    ) -> Result<Option<WatchMessage>, String> {
        let max_wait = Duration::from_millis(250);
        let timeout = deadline
            .map(|deadline| deadline.saturating_duration_since(Instant::now()))
            .unwrap_or(max_wait)
            .min(max_wait);
        let message = read_channel(&self.messages.rx, timeout)?;
        Ok(message.or_else(|| (!should_stop() && deadline_due(deadline)).then(WatchMessage::wake)))
    }
}
