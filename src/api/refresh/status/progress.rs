use super::{RefreshStatus, RefreshStatusMetrics};
use crate::api::refresh::state::clock::unix_ms;

impl RefreshStatus {
    pub(in crate::api::refresh) fn note_pending(&mut self, timestamp_unix_ms: u128) {
        self.pending = true;
        self.oldest_pending_unix_ms.get_or_insert(timestamp_unix_ms);
    }

    pub(in crate::api::refresh) fn begin_refresh(&mut self, backend: &str) {
        self.task_alive = true;
        self.state = "running".to_string();
        self.refreshing_epoch = self.dirty_epoch;
        self.backend = backend.to_string();
        self.refreshing = true;
        self.note_pending(unix_ms());
        self.next_retry_unix_ms = None;
        self.last_error = None;
    }

    pub(in crate::api::refresh) fn acknowledge_through(
        &mut self,
        epoch: u64,
        successful_at_unix_ms: u128,
    ) {
        let acknowledged = epoch.min(self.dirty_epoch);
        self.reconciled_epoch = self.reconciled_epoch.max(acknowledged);
        self.last_successful_reconciliation_unix_ms = Some(successful_at_unix_ms);
        self.pending = self.reconciled_epoch < self.dirty_epoch;
        if !self.pending {
            self.oldest_pending_unix_ms = None;
        }
    }

    pub(in crate::api::refresh) fn record_refresh_success(
        &mut self,
        metrics: RefreshStatusMetrics<'_>,
    ) {
        self.backend = metrics.backend.to_string();
        self.task_alive = true;
        self.state = "running".to_string();
        if self.role == "blocked" {
            self.role = "leader".to_string();
            self.leader_pid = Some(std::process::id());
        }
        self.refreshing = false;
        let successful_at = unix_ms();
        self.last_refresh_unix_ms = Some(successful_at);
        self.next_retry_unix_ms = None;
        self.last_error = None;
        self.last_error_count = 0;
        self.last_retry_unix_ms = None;
        self.blocked_retry_count = 0;
        self.acknowledge_through(self.refreshing_epoch, successful_at);
        self.record_build_metrics(metrics);
    }

    pub(super) fn record_build_metrics(&mut self, metrics: RefreshStatusMetrics<'_>) {
        let build = &mut self.build;
        build.last_event_count = metrics.event_count;
        build.last_changed_paths = metrics.changed_paths;
        build.last_rebuilt = metrics.rebuilt;
        build.last_deleted = metrics.deleted;
        build.last_database_written = metrics.database_written;
        build.coalesced_event_count = build
            .coalesced_event_count
            .saturating_add(metrics.event_count.saturating_sub(1));
        build.overflow_count = build.overflow_count.saturating_add(metrics.overflow_count);
        build.filtered_event_count = build
            .filtered_event_count
            .saturating_add(metrics.filtered_event_count);
        if metrics.database_written
            || (crate::api::syntax_v6() && (metrics.rebuilt > 0 || metrics.deleted > 0))
        {
            build.last_noop_reason = None;
            build.phase_high_water_marks = metrics.phase_high_water_marks.clone();
            build.spill_bytes = metrics.spill_bytes;
        } else {
            build.deduplicated_refresh_count = build.deduplicated_refresh_count.saturating_add(1);
            build.last_noop_reason = Some("active_generation_current".to_string());
        }
    }
}
