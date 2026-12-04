use super::RefreshRetryPolicy;
use std::time::Duration;

impl Default for RefreshRetryPolicy {
    fn default() -> Self {
        Self {
            initial_delay: Duration::from_millis(100),
            max_delay: Duration::from_millis(1_000),
        }
    }
}

impl RefreshRetryPolicy {
    pub(in crate::api::refresh) fn take_delay(self, next_delay: &mut Duration) -> Duration {
        let delay = *next_delay;
        *next_delay = delay.saturating_mul(2).min(self.max_delay);
        delay
    }
}
