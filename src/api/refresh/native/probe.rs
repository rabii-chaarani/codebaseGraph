use super::{
    probe_events::{receive_probe, WatchProbeOutcome, WatchReceiver},
    probe_file::{watch_probe_timeout, write_watch_probe},
    probe_paths::watch_probe_dir,
    resources::NativeWatchResources,
};
use std::fs;
use std::path::Path;

pub(in crate::api::refresh) fn probe_native_watcher(
    source_root: &Path,
    current_dir: &Path,
    rx: &WatchReceiver,
) -> Result<WatchProbeOutcome, String> {
    let timeout = watch_probe_timeout();
    let probe_dir = watch_probe_dir(source_root);
    let probe_path = write_watch_probe(&probe_dir)?;
    let mut outcome = receive_probe(&probe_dir, source_root, current_dir, rx, timeout)?;
    let _ = fs::remove_file(&probe_path);
    if !outcome.delivered && outcome.reason.is_none() {
        outcome.reason = Some("probe_timeout".to_string());
    }
    Ok(outcome)
}

impl NativeWatchResources {
    pub(in crate::api::refresh) fn probe(&mut self) -> Result<Option<String>, String> {
        let outcome =
            probe_native_watcher(&self.source_root, &self.current_dir, &self.messages.rx)?;
        self.messages.queued = outcome.queued;
        Ok(if outcome.delivered {
            None
        } else {
            outcome.reason
        })
    }
}
