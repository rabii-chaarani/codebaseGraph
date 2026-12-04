use super::{execute_refresh_operation, RefreshExecutionPlan};
use crate::api::refresh::state::RefreshState;
use crate::materialization_worker::execute_refresh_worker_cancellable;
use crate::protocol::NativeSyntaxMaterializationResponse;
use std::sync::Arc;

impl RefreshExecutionPlan {
    pub(in crate::api::refresh) fn execute(
        &self,
        candidate_paths: Vec<String>,
    ) -> Result<NativeSyntaxMaterializationResponse, String> {
        let options = self.resolve_options()?;
        execute_refresh_operation(&options, candidate_paths)
    }

    pub(in crate::api::refresh) fn execute_isolated(
        &self,
        candidate_paths: Vec<String>,
        state: &Arc<RefreshState>,
    ) -> Result<NativeSyntaxMaterializationResponse, String> {
        let options = self.resolve_options()?;
        execute_refresh_worker_cancellable(
            &options,
            candidate_paths,
            |pid| state.set_worker_pid(pid),
            || state.is_stopping(),
        )
    }
}
