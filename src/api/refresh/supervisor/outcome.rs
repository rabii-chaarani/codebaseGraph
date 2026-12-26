use super::{supervisor_wait, RefreshSupervisor};
use crate::api::lifecycle::is_retryable_refresh_failure;
use crate::api::refresh::state::clock::unix_ms;
use std::time::Duration;

impl<'a> RefreshSupervisor<'a> {
    pub(super) fn wait_policy_disabled(&self) {
        let delay = Duration::from_secs(5);
        self.state
            .mark_policy_disabled_until(unix_ms().saturating_add(delay.as_millis()));
        supervisor_wait(self.state, delay);
    }

    pub(super) fn finish_leader(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.retry_delay = Self::RETRY.initial_delay;
                self.blocked_delay = Self::BLOCKED.initial_delay;
            }
            Err(error)
                if is_retryable_refresh_failure(&error)
                    || error.contains("refresh configuration changed") =>
            {
                let delay = Self::RETRY.take_delay(&mut self.retry_delay);
                self.state
                    .mark_retrying(unix_ms().saturating_add(delay.as_millis()));
                supervisor_wait(self.state, delay);
            }
            Err(error) => self.wait_blocked("blocked", error),
        }
    }

    pub(super) fn wait_blocked(&mut self, backend: &str, error: String) {
        self.state.set_error(backend, error);
        let delay = Self::BLOCKED.take_delay(&mut self.blocked_delay);
        self.state
            .mark_blocked_until(unix_ms().saturating_add(delay.as_millis()));
        supervisor_wait(self.state, delay);
    }
}
