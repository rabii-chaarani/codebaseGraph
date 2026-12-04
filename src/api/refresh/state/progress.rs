use super::{clock::unix_ms, RefreshState};
use crate::api::refresh::status::RefreshStatusMetrics;

impl RefreshState {
    pub(crate) fn mark_pending(&self) {
        self.update(|status| {
            status.note_pending(unix_ms());
        });
    }

    /// Mark a new source change epoch.  The returned epoch can be captured by
    /// an in-flight reconciliation and acknowledged after it completes.
    pub(crate) fn mark_dirty(&self) -> u64 {
        self.mark_dirty_at(unix_ms())
    }

    pub(in crate::api::refresh) fn mark_dirty_at(&self, timestamp_unix_ms: u128) -> u64 {
        if let Ok(mut status) = self.status.lock() {
            status.dirty_epoch = status.dirty_epoch.saturating_add(1);
            status.note_pending(timestamp_unix_ms);
            status.dirty_epoch
        } else {
            0
        }
    }

    /// Acknowledge work through `epoch` after a successful reconciliation.
    /// A newer dirty epoch remains pending and keeps its original age.
    #[allow(dead_code)]
    pub(crate) fn acknowledge_reconciliation(&self, epoch: u64) {
        self.update(|status| {
            status.acknowledge_through(epoch, unix_ms());
        });
    }

    pub(crate) fn set_worker_pid(&self, pid: Option<u32>) {
        self.update(|status| {
            status.worker_pid = pid;
        });
    }

    pub(crate) fn mark_refreshing(&self, backend: &str) {
        self.update(|status| {
            status.begin_refresh(backend);
        });
    }

    pub(crate) fn mark_refresh_error(
        &self,
        backend: &str,
        event_count: usize,
        changed_paths: usize,
        error: String,
        retrying: bool,
    ) {
        self.update(|status| {
            status.record_refresh_error(backend, event_count, changed_paths, error, retrying);
        });
    }

    pub(crate) fn mark_refreshed(&self, metrics: RefreshStatusMetrics<'_>) {
        self.update(|status| {
            status.record_refresh_success(metrics);
        });
    }
}
