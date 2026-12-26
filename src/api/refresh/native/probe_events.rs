use super::message::WatchMessage;
use super::probe_paths::watch_event_is_under_dir;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use std::time::Instant;

pub(super) fn receive_probe(
    probe_dir: &Path,
    source_root: &Path,
    current_dir: &Path,
    rx: &WatchReceiver,
    timeout: Duration,
) -> Result<WatchProbeOutcome, String> {
    let started = Instant::now();
    let mut outcome = WatchProbeOutcome::default();
    while started.elapsed() < timeout {
        match rx.recv_timeout(timeout.saturating_sub(started.elapsed())) {
            Ok(WatchMessage::Event(event)) => {
                outcome.delivered = true;
                if !watch_event_is_under_dir(&event, probe_dir, source_root, current_dir) {
                    outcome.queued.push_back(WatchMessage::Event(event));
                }
            }
            Ok(WatchMessage::Error(error)) => {
                outcome.reason = Some("watcher_error".to_string());
                outcome.queued.push_back(WatchMessage::Error(error));
                break;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => break,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err("filesystem watcher stopped during health probe".to_string());
            }
        }
    }
    Ok(outcome)
}

#[derive(Debug, Default)]
pub(crate) struct WatchProbeOutcome {
    pub(crate) delivered: bool,
    pub(crate) queued: VecDeque<WatchMessage>,
    pub(crate) reason: Option<String>,
}

pub(super) type WatchReceiver = Receiver<WatchMessage>;
