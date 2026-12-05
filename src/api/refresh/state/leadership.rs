use super::RefreshState;

impl RefreshState {
    pub(crate) fn mark_leader(&self) {
        self.update(|status| {
            status.task_alive = true;
            status.state = "running".to_string();
            status.role = "leader".to_string();
            status.leader_pid = Some(std::process::id());
            status.enabled = true;
        });
    }

    pub(crate) fn mark_standby(&self) {
        self.update(|status| {
            status.task_alive = true;
            status.state = "standby".to_string();
            status.role = "standby".to_string();
            status.leader_pid = None;
            status.worker_pid = None;
            status.backend = "standby".to_string();
            status.refreshing = false;
            status.enabled = true;
        });
    }

    pub(crate) fn set_backend(&self, backend: &str) {
        self.update(|status| {
            status.task_alive = true;
            if status.state != "standby" {
                status.state = "running".to_string();
            }
            status.backend = backend.to_string();
            status.enabled = true;
            status.last_error = None;
            status.next_retry_unix_ms = None;
        });
    }

    pub(crate) fn set_error(&self, backend: &str, error: String) {
        self.update(|status| {
            status.backend = backend.to_string();
            status.enabled = true;
            if backend == "failed" {
                // The owned service calls this form only after its task
                // has actually terminated.  Fallback errors use another
                // backend (currently `poll`) and must keep reporting the
                // still-live owner while the fallback loop takes over.
                status.task_alive = false;
                status.state = "stopped".to_string();
                status.role = "stopped".to_string();
                status.leader_pid = None;
                status.worker_pid = None;
                status.refreshing = false;
            } else {
                status.task_alive = true;
                if status.state != "standby" {
                    status.state = "running".to_string();
                }
            }
            status.next_retry_unix_ms = None;
            status.last_error = Some(error);
            status.last_error_count = status.last_error_count.saturating_add(1);
        });
    }

    pub(crate) fn disable(&self, backend: &str, error: String) {
        self.update(|status| {
            status.backend = backend.to_string();
            status.enabled = false;
            status.task_alive = false;
            status.state = "disabled".to_string();
            status.role = "disabled".to_string();
            status.leader_pid = None;
            status.worker_pid = None;
            status.refreshing = false;
            status.pending = false;
            status.next_retry_unix_ms = None;
            status.last_error = Some(error);
            status.last_error_count = status.last_error_count.saturating_add(1);
        });
    }
}
