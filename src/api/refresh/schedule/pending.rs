use super::{PendingWatchRefresh, WatchSchedule};
use crate::api::refresh::batch::WatchChangeBatch;
use std::time::Duration;
use std::time::Instant;

impl WatchSchedule {
    pub(in crate::api::refresh) fn new(
        reconcile_interval: Option<Duration>,
        max_iterations: Option<usize>,
    ) -> Self {
        Self {
            pending: None,
            reconcile_interval,
            next_reconciliation: reconcile_interval.map(|interval| Instant::now() + interval),
            completed: 0,
            max_iterations,
        }
    }

    pub(in crate::api::refresh) fn wake_deadline(&self) -> Option<Instant> {
        self.pending
            .as_ref()
            .map(|pending| pending.retry_at)
            .or(self.next_reconciliation)
    }

    pub(super) fn defer(&mut self, batch: WatchChangeBatch, retry_at: Instant) {
        self.pending = Some(PendingWatchRefresh { batch, retry_at });
    }

    pub(super) fn merge_pending(
        &mut self,
        batch: WatchChangeBatch,
    ) -> (WatchChangeBatch, Option<Instant>) {
        match self.pending.take() {
            Some(mut pending) => {
                pending.batch.merge(&batch);
                (pending.batch, Some(pending.retry_at))
            }
            None => (batch, None),
        }
    }
}
