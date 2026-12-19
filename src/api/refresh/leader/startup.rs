use super::model::LeaderWatch;
use crate::api::refresh::batch::pending::reconciliation_batch;
use crate::api::refresh::snapshot::watch_file_snapshot;

impl LeaderWatch<'_> {
    pub(super) fn start_poll(&self, fallback: Option<String>) -> Result<(), String> {
        match fallback {
            Some(error) => self.service.state.set_error("poll", error),
            None => self.service.state.set_backend("poll"),
        }
        let startup_snapshot = watch_file_snapshot(self.filter)?;
        self.reconcile_at_startup("poll")?;
        self.watch_poll_with_snapshot(startup_snapshot)
    }

    pub(super) fn reconcile_at_startup(&self, backend: &str) -> Result<(), String> {
        self.service.state.mark_dirty();
        if self
            .service
            .refresh_batch(backend, &reconciliation_batch())?
        {
            return Ok(());
        }
        Err(self
            .service
            .state
            .snapshot()
            .last_error
            .unwrap_or_else(|| "startup repository reconciliation failed".to_string()))
    }

    pub(super) fn watch_poll(&self) -> Result<(), String> {
        self.service.state.set_backend("poll");
        self.watch_poll_with_snapshot(watch_file_snapshot(self.filter)?)
    }
}
