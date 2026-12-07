use super::super::RecoveryMode;
use super::progress::RecoveryProgress;
use super::{complete::RecoveredRun, journal, registration};
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use crate::storage::managed::ManagedStore;
use std::ops::ControlFlow;
use std::path::Path;

impl ManagedStore {
    pub(super) fn recover_run(
        &self,
        path: &Path,
        name: &str,
        progress: &mut RecoveryProgress<'_>,
        mode: RecoveryMode,
        mutation: &ReferenceMutation<'_>,
    ) -> Result<(), NativeError> {
        let Some(claim) = self.claim_replay(path, progress)? else {
            return Ok(());
        };
        let ControlFlow::Continue(registration) =
            registration::read_registration(path, &claim, progress.report, mode, mutation)
        else {
            return Ok(());
        };
        let Some(journal) = journal::read_current_journal(path, name)? else {
            return Ok(());
        };
        let resolution = self.replay_run_journal(path, &journal, progress)?;
        let run = RecoveredRun {
            path,
            lease: claim.lease,
            registration,
            journal: &journal,
            resolution,
        };
        self.complete_run(run, progress, mode, mutation);
        Ok(())
    }
}
