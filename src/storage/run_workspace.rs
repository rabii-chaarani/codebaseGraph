mod cleanup;
#[cfg(test)]
mod creation;
mod scope;
mod state;

#[cfg(test)]
pub(super) use self::cleanup::remove_run_root_confined;
pub(crate) use self::scope::ParentRunScope;
pub(super) use self::state::ensure_persisted_cleanup_allowed;
pub(crate) use self::state::{RunJournal, RunPhase, RunWorkspaceRecovery};

use crate::storage::locks::RunLease;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct RunWorkspace {
    root: PathBuf,
    #[cfg(test)]
    run_id: String,
    lease: Option<std::sync::Arc<RunLease>>,
    finished: bool,
    cleanup_barrier: Option<PathBuf>,
    _reference_mutation: Option<ReferenceMutation<'static>>,
    workspace_registration: Option<
        std::sync::Arc<crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration>,
    >,
}

impl RunWorkspace {
    /// Retain the publication journal for replay and release the actual writer.
    #[cfg(test)]
    pub(crate) fn retain_for_recovery(mut self) {
        self.release_owner();
        drop(self._reference_mutation.take());
    }

    fn release_owner(&mut self) {
        // Set destructor state before releasing the actual workspace lease,
        // even if the physical root remains for bounded collection.
        self.finished = true;
        drop(self.lease.take());
    }
}

impl Drop for RunWorkspace {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        // Registered roots must pass the same startup/output/containment
        // closure as explicit finish. Failed closure leaves the root intact.
        let _ = self.finish_inner(Some("workspace dropped without finish or abort".into()));
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "run_workspace/tests/retain_recovery_tests.rs"]
mod retain_recovery_tests;
