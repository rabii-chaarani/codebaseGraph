use super::RefreshStatus;
use crate::api::refresh::state::clock::unix_ms;

impl RefreshStatus {
    pub(in crate::api::refresh) fn record_refresh_error(
        &mut self,
        backend: &str,
        event_count: usize,
        changed_paths: usize,
        error: String,
        retrying: bool,
    ) {
        self.backend = backend.to_string();
        self.task_alive = true;
        self.refreshing = false;
        self.note_pending(unix_ms());
        if retrying {
            self.state = "retrying".to_string();
            self.next_retry_unix_ms = None;
        } else {
            self.block_after_failure();
        }
        self.last_error = Some(error);
        self.last_error_count = self.last_error_count.saturating_add(1);
        self.last_retry_unix_ms = retrying.then_some(unix_ms());
        self.build.last_event_count = event_count;
        self.build.last_changed_paths = changed_paths;
    }

    pub(super) fn block_after_failure(&mut self) {
        self.state = "blocked".to_string();
        self.role = "blocked".to_string();
        self.leader_pid = None;
        self.worker_pid = None;
        self.blocked_retry_count = self.blocked_retry_count.saturating_add(1);
        let shift = self.blocked_retry_count.saturating_sub(1).min(4);
        let delay_seconds = 5_u64.saturating_mul(1_u64 << shift);
        self.next_retry_unix_ms =
            Some(unix_ms().saturating_add(u128::from(delay_seconds.min(60)) * 1_000));
    }
}
