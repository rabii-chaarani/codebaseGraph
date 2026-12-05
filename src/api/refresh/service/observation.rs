use super::StateRefreshObserver;
use crate::api::refresh::retry::RefreshObserver;
use crate::api::refresh::state::RefreshState;
use crate::api::refresh::status::RefreshStatusMetrics;
use crate::protocol::NativeSyntaxMaterializationResponse;
use std::sync::Arc;

impl RefreshObserver for StateRefreshObserver<'_> {
    fn before_attempt(&mut self, _event_count: usize, _changed_paths: usize) -> Result<(), String> {
        self.state.mark_pending();
        self.state.mark_refreshing(self.backend);
        Ok(())
    }

    fn on_success(
        &mut self,
        response: &NativeSyntaxMaterializationResponse,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String> {
        self.state.mark_refreshed(RefreshStatusMetrics {
            backend: self.backend,
            event_count,
            changed_paths,
            rebuilt: response.diff.rebuild_paths().len(),
            deleted: response.diff.deleted.len(),
            database_written: response.database_written,
            overflow_count: self.overflow_count,
            filtered_event_count: self.filtered_event_count,
            phase_high_water_marks: &response.phase_high_water_marks,
            spill_bytes: response.spill_bytes,
        });
        Ok(())
    }

    fn on_error(
        &mut self,
        error: &str,
        retrying: bool,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String> {
        self.state.mark_refresh_error(
            self.backend,
            event_count,
            changed_paths,
            error.to_string(),
            retrying,
        );
        Ok(())
    }
}

impl<'a> StateRefreshObserver<'a> {
    pub(super) fn new(
        state: &'a Arc<RefreshState>,
        backend: &'a str,
        overflow_count: usize,
        filtered_event_count: usize,
    ) -> Self {
        Self {
            state,
            backend,
            overflow_count,
            filtered_event_count,
        }
    }
}
