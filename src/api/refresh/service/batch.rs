use super::{RefreshMaintenanceCompletion, RefreshServiceContext, StateRefreshObserver};
use crate::api::refresh::batch::WatchChangeBatch;
use crate::api::refresh::retry::execute_refresh_with_policy_limit;
use crate::api::refresh::retry::RefreshRetryPolicy;
use crate::api::refresh::state::clock::unix_ms;

impl Drop for RefreshMaintenanceCompletion<'_> {
    fn drop(&mut self) {
        self.0.request_maintenance_completion();
    }
}

impl<'a> RefreshServiceContext<'a> {
    pub(in crate::api::refresh) fn refresh_batch(
        &self,
        backend: &'a str,
        batch: &WatchChangeBatch,
    ) -> Result<bool, String> {
        // First local, last dropped: materialization workers, observer and all
        // producer guards unwind before scheduling their completion opportunity.
        let _maintenance_completion = RefreshMaintenanceCompletion(self.state);
        let mut observer = StateRefreshObserver::new(
            self.state,
            backend,
            batch.overflow_count,
            batch.filtered_event_count,
        );
        let result = execute_refresh_with_policy_limit(
            &mut observer,
            batch.event_count,
            &batch.paths,
            batch.full_rescan,
            RefreshRetryPolicy::default(),
            Some(4),
            |candidate_paths| self.execution.execute_isolated(candidate_paths, self.state),
        )?;
        let active = !self.state.is_stopping();
        if active && !result {
            self.publish_retry_deadline();
        }
        Ok(active && result)
    }

    fn publish_retry_deadline(&self) {
        match self.state.snapshot().state.as_str() {
            "retrying" => self.state.mark_retrying(unix_ms().saturating_add(1_000)),
            "blocked" if self.state.snapshot().next_retry_unix_ms.is_none() => self
                .state
                .mark_blocked_until(unix_ms().saturating_add(5_000)),
            _ => {}
        }
    }
}
