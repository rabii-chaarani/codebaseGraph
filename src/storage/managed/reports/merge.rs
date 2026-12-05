use super::ManagedJanitorReport;

impl ManagedJanitorReport {
    pub(crate) fn merge_latest(&mut self, mut latest: Self) {
        self.issue_count = self.issue_count.saturating_add(latest.issue_count);
        if self.first_issue.is_none() {
            self.first_issue = latest.first_issue.take();
        }
        if latest.observation_complete {
            self.pending = latest.pending;
            self.legacy = latest.legacy;
        } else {
            self.pending |= latest.pending;
            self.legacy.run_recovery.skipped_locked = self
                .legacy
                .run_recovery
                .skipped_locked
                .max(latest.legacy.run_recovery.skipped_locked);
            self.legacy.retired_pending = self
                .legacy
                .retired_pending
                .max(latest.legacy.retired_pending);
            self.legacy.retired_generations_pending = self.legacy.retired_pending;
        }
        self.observation_complete &= latest.observation_complete;
        self.deferred_reason = latest.deferred_reason.or(self.deferred_reason);
    }
}
