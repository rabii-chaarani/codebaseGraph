mod database;
mod manifest;

use crate::error::NativeError;
use crate::storage::direct::journal::{DirectPublishJournal, DirectPublishPhase};
use crate::storage::direct::DirectStore;

impl DirectStore {
    pub(in crate::storage::direct) fn resume_publish(
        &self,
        mut journal: DirectPublishJournal,
    ) -> Result<(), NativeError> {
        self.ensure_publication_registry_empty()?;
        self.replay_database(&mut journal)?;
        self.replay_manifest(&mut journal)?;
        if journal.phase == DirectPublishPhase::ManifestPromoted {
            journal.phase = DirectPublishPhase::Committed;
            self.write_journal(&journal)?;
        }
        Ok(())
    }
}
