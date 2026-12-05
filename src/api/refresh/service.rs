mod batch;
mod observation;
mod retry_timing;

use super::execution::RefreshExecutionPlan;
use super::state::RefreshState;
use std::sync::Arc;

struct RefreshMaintenanceCompletion<'a>(&'a RefreshState);

#[derive(Clone, Copy, Debug)]
pub(super) struct RefreshServiceContext<'a> {
    pub(super) state: &'a Arc<RefreshState>,
    execution: &'a RefreshExecutionPlan,
}

struct StateRefreshObserver<'a> {
    state: &'a Arc<RefreshState>,
    backend: &'a str,
    overflow_count: usize,
    filtered_event_count: usize,
}

impl<'a> RefreshServiceContext<'a> {
    pub(super) fn new(state: &'a Arc<RefreshState>, execution: &'a RefreshExecutionPlan) -> Self {
        Self { state, execution }
    }
}
