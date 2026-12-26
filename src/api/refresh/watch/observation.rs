use super::BoundRefreshWatchObserver;
use crate::{
    api::{
        contracts::{RefreshWatchObserver, RefreshWatchSummary},
        refresh::{
            batch::WatchChangeBatch,
            execution::RefreshExecutionPlan,
            retry::{execute_refresh_with_policy, RefreshObserver, RefreshRetryPolicy},
        },
    },
    protocol::NativeSyntaxMaterializationResponse,
};

pub(super) fn refresh_watch_batch(
    observer: &mut impl RefreshWatchObserver,
    backend: &str,
    execution: &RefreshExecutionPlan,
    batch: &WatchChangeBatch,
    after_attempt: &mut impl FnMut(),
) -> Result<bool, String> {
    let mut bound_observer = BoundRefreshWatchObserver { observer, backend };
    execute_refresh_with_policy(
        &mut bound_observer,
        batch.event_count,
        &batch.paths,
        batch.full_rescan,
        RefreshRetryPolicy::default(),
        |candidate_paths| {
            let result = execution.execute(candidate_paths);
            after_attempt();
            result
        },
    )
}

impl<O: RefreshWatchObserver> RefreshObserver for BoundRefreshWatchObserver<'_, O> {
    fn on_success(
        &mut self,
        response: &NativeSyntaxMaterializationResponse,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String> {
        self.observer.on_success(
            Some(self.backend),
            &refresh_watch_summary(response),
            event_count,
            changed_paths,
        )
    }

    fn on_error(
        &mut self,
        error: &str,
        retrying: bool,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String> {
        self.observer
            .on_error(self.backend, error, retrying, event_count, changed_paths)
    }
}

pub(super) fn refresh_watch_summary(
    response: &NativeSyntaxMaterializationResponse,
) -> RefreshWatchSummary {
    RefreshWatchSummary {
        rebuilt: response.diff.rebuild_paths().len(),
        deleted: response.diff.deleted.len(),
        skipped: response.skipped,
        database_written: response.database_written,
    }
}
