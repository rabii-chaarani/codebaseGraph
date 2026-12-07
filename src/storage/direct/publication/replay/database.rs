use crate::error::NativeError;
use crate::storage::direct::bundle::{
    checksum::validate_checksum, promote_database_bundle, validate_sidecar_checksums,
};
use crate::storage::direct::journal::{DirectPublishJournal, DirectPublishPhase};
use crate::storage::direct::DirectStore;

impl DirectStore {
    pub(super) fn replay_database(
        &self,
        journal: &mut DirectPublishJournal,
    ) -> Result<(), NativeError> {
        if journal.phase == DirectPublishPhase::Prepared {
            promote_database_bundle(journal)?;
            verify_database(journal)?;
            journal.phase = DirectPublishPhase::DatabasePromoted;
            self.write_journal(journal)?;
        }
        verify_database(journal)
    }
}

fn verify_database(journal: &DirectPublishJournal) -> Result<(), NativeError> {
    validate_checksum(&journal.db_path, &journal.db_sha256, "database")?;
    validate_sidecar_checksums(&journal.db_path, &journal.sidecar_sha256)
}
