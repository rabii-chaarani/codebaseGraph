use crate::error::NativeError;
use crate::storage::managed::{
    publication::PublicationFailure,
    reports::ManagedPublication,
    write::{abort::abort_workspace_after_error, ManagedWriteSession},
};
use crate::storage::run_workspace::{RunPhase, RunWorkspace};

impl ManagedWriteSession {
    pub(super) fn publish_workspace(
        &mut self,
        workspace: RunWorkspace,
    ) -> Result<ManagedPublication, NativeError> {
        let attempt = workspace
            .mark_phase(RunPhase::Publishing, None, None)
            .map_err(PublicationFailure::before)
            .and_then(|()| {
                self.store
                    .publish_candidate_inner_typed(&workspace, &self.candidate.generation_id)
            });
        match attempt {
            Ok(janitor) => Ok(self.complete_publication(workspace, janitor)),
            Err(failure) => Err(self.finish_failed_publication(workspace, failure)),
        }
    }

    fn finish_failed_publication(
        &mut self,
        workspace: RunWorkspace,
        failure: PublicationFailure,
    ) -> NativeError {
        self.finished = true;
        let error = if failure.may_have_effects {
            workspace.retain_for_recovery();
            failure.source
        } else {
            abort_workspace_after_error(workspace, failure.source)
        };
        drop(self.writer_lease.take());
        error
    }
}
