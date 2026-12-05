use super::progress::RecoveryProgress;
use crate::error::NativeError;
use crate::storage::managed::{
    publication::transaction::{PublicationMode, RunResolution},
    ManagedStore,
};
use crate::storage::run_workspace::{RunJournal, RunPhase};
use std::path::Path;

impl ManagedStore {
    pub(super) fn replay_run_journal(
        &self,
        path: &Path,
        journal: &RunJournal,
        progress: &mut RecoveryProgress<'_>,
    ) -> Result<Option<RunResolution>, NativeError> {
        if !matches!(journal.phase, RunPhase::Publishing | RunPhase::Published) {
            return Ok(None);
        }
        let resolution = self
            .finish_run_transaction_locked(journal, path, progress.active, PublicationMode::Recover)
            .map_err(|failure| failure.source)?;
        progress.replayed();
        Ok(Some(resolution))
    }
}
