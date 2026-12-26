use super::{BatchRefresh, WatchLoopHooks, WatchSchedule};
use crate::api::refresh::batch::WatchChangeBatch;
use std::time::Instant;

impl WatchSchedule {
    pub(in crate::api::refresh) fn refresh(
        &mut self,
        batch: WatchChangeBatch,
        configuration_changed: bool,
        hooks: &WatchLoopHooks<'_>,
        refresh: &mut BatchRefresh<'_>,
    ) -> Result<bool, String> {
        let Some(batch) = self.prepare(batch, configuration_changed, hooks)? else {
            return Ok(false);
        };
        if !refresh(&batch)? {
            let retry_delay = (hooks.retry_delay)();
            self.defer(batch, Instant::now() + retry_delay);
            return Ok(false);
        }
        if batch.full_rescan {
            self.next_reconciliation = self
                .reconcile_interval
                .map(|interval| Instant::now() + interval);
        }
        self.completed += 1;
        Ok(self.max_iterations.is_some_and(|max| self.completed >= max))
    }
}
