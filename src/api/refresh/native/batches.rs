use super::resources::{queue::WatchInput, NativeWatchResources};
use crate::api::contracts::RefreshLoopConfig;
use crate::api::refresh::batch::pending::reconciliation_batch;
use crate::api::refresh::batch::WatchChangeBatch;
use crate::api::refresh::batch::{collection::collect_watch_batch, events::WatchClassifier};
use crate::api::refresh::schedule::deadline_due;
use std::time::Instant;

impl NativeWatchResources {
    pub(super) fn next_batch(
        &mut self,
        config: RefreshLoopConfig,
        deadline: Option<Instant>,
        should_stop: &dyn Fn() -> bool,
        classify: &mut WatchClassifier<'_>,
    ) -> Result<Option<WatchChangeBatch>, String> {
        let first = match self.messages.queued.pop_front() {
            Some(message) => Some(message),
            None => self.receive(deadline, should_stop)?,
        };
        let Some(first) = first else { return Ok(None) };
        let mut input = WatchInput {
            rx: &self.messages.rx,
            overflowed: Some(&self.messages.overflowed),
            queued: &mut self.messages.queued,
        };
        let batch = collect_watch_batch(
            classify(first)?,
            &mut input,
            classify,
            config.debounce,
            config.max_wait,
        )?;
        Ok(batch.or_else(|| deadline_due(deadline).then(reconciliation_batch)))
    }
}
