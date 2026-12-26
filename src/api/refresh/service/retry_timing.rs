use super::RefreshServiceContext;
use crate::api::refresh::state::clock::unix_ms;
use std::time::Duration;

impl<'a> RefreshServiceContext<'a> {
    pub(in crate::api::refresh) fn retry_delay(&self) -> Duration {
        let now = unix_ms();
        self.state
            .snapshot()
            .next_retry_unix_ms
            .and_then(|deadline| deadline.checked_sub(now))
            .map(|millis| Duration::from_millis(millis.min(u128::from(u64::MAX)) as u64))
            .filter(|delay| !delay.is_zero())
            .unwrap_or_else(|| Duration::from_secs(1))
    }
}
