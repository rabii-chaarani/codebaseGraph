use super::{clock::unix_ms, RefreshState};

impl RefreshState {
    /// Record a retry schedule supplied by a supervising loop.
    pub(crate) fn mark_retrying(&self, next_retry_unix_ms: u128) {
        self.update(|status| {
            status.task_alive = true;
            status.state = "retrying".to_string();
            status.refreshing = false;
            status.note_pending(unix_ms());
            status.next_retry_unix_ms = Some(next_retry_unix_ms);
        });
    }

    /// Mark a live task as blocked on a non-retryable error while retaining
    /// unsatisfied work for later recovery.
    pub(crate) fn mark_blocked(&self) {
        self.leave_leadership("blocked", true);
    }

    pub(crate) fn mark_blocked_until(&self, next_retry_unix_ms: u128) {
        self.mark_blocked();
        self.update(|status| {
            status.next_retry_unix_ms = Some(next_retry_unix_ms);
        });
    }

    /// Mark the refresh task as terminal.  Terminal tasks must not retain
    /// leadership or worker identity in status.
    pub(crate) fn mark_stopped(&self) {
        self.leave_leadership("stopped", false);
    }

    fn leave_leadership(&self, state: &str, task_alive: bool) {
        self.update(|status| {
            status.task_alive = task_alive;
            status.state = state.to_string();
            status.role = state.to_string();
            status.leader_pid = None;
            status.worker_pid = None;
            status.refreshing = false;
            if status.pending && status.oldest_pending_unix_ms.is_none() {
                status.oldest_pending_unix_ms = Some(unix_ms());
            }
            status.next_retry_unix_ms = None;
        });
    }

    pub(crate) fn mark_policy_disabled(&self) {
        self.update(|status| {
            status.enabled = false;
            status.task_alive = true;
            status.state = "disabled".to_string();
            status.role = "disabled".to_string();
            status.leader_pid = None;
            status.worker_pid = None;
            status.refreshing = false;
            status.next_retry_unix_ms = None;
        });
    }

    pub(crate) fn mark_policy_disabled_until(&self, next_retry_unix_ms: u128) {
        self.mark_policy_disabled();
        self.update(|status| {
            status.next_retry_unix_ms = Some(next_retry_unix_ms);
        });
    }
}
