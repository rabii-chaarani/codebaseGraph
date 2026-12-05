mod abort;
mod admission;
mod candidate;
mod paths;
mod publication;
mod reconcile;

#[cfg(test)]
mod tests;

use self::candidate::ManagedCandidate;
#[cfg(test)]
use super::reports::ManagedJanitorReport;
use super::{generation::ActiveGeneration, ManagedStore};
use crate::error::NativeError;
use crate::storage::locks::WriterLease;
use crate::storage::run_workspace::RunWorkspace;

#[derive(Debug)]
pub(crate) struct ManagedWriteSession {
    store: ManagedStore,
    workspace: Option<RunWorkspace>,
    writer_lease: Option<WriterLease>,
    pub candidate: ManagedCandidate,
    pub base_generation: Option<ActiveGeneration>,
    ready: bool,
    finished: bool,
    #[cfg(test)]
    publication_report: Option<ManagedJanitorReport>,
}

impl ManagedWriteSession {
    pub(crate) fn writer_lease(&self) -> Result<&WriterLease, NativeError> {
        // The writer protects the session through optional publication finalization.
        self.writer_lease
            .as_ref()
            .ok_or_else(|| NativeError::InvalidInput("write session is finished".into()))
    }

    pub(crate) fn finish_without_cleanup(mut self) {
        // Treat the workspace as handed off before releasing writer ownership.
        self.finished = true;
        drop(self.writer_lease.take());
    }

    pub(super) fn take_workspace(&mut self) -> Result<RunWorkspace, NativeError> {
        self.workspace.take().ok_or_else(|| {
            NativeError::InvalidInput("managed write session has already been finished".to_string())
        })
    }
}

impl Drop for ManagedWriteSession {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        // Abort an unhanded workspace while the writer is still held.
        if let Some(workspace) = self.workspace.take() {
            let _ = workspace.abort(Some(
                "managed write session dropped without publish".to_string(),
            ));
        }
    }
}
