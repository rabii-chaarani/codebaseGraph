use super::{deadline_due, WatchLoopHooks, WatchSchedule};
use crate::api::refresh::batch::WatchChangeBatch;

impl WatchSchedule {
    pub(super) fn prepare(
        &mut self,
        mut batch: WatchChangeBatch,
        configuration_changed: bool,
        hooks: &WatchLoopHooks<'_>,
    ) -> Result<Option<WatchChangeBatch>, String> {
        if configuration_changed {
            batch.configuration_changed = true;
            batch.mark_full_rescan();
        }
        let (mut batch, retry_at) = self.merge_pending(batch);
        if batch.event_count > 0 || retry_at.is_none() {
            (hooks.before_refresh)(&batch);
        }
        if hooks.restart_on_config && batch.configuration_changed {
            return Err("refresh configuration changed; rebuilding watcher".to_string());
        }
        let retry_due = deadline_due(retry_at);
        if retry_due || deadline_due(self.next_reconciliation) {
            batch.mark_full_rescan();
        }
        if let Some(retry_at) = retry_at.filter(|_| !retry_due) {
            self.defer(batch, retry_at);
            return Ok(None);
        }
        Ok(Some(batch))
    }
}
