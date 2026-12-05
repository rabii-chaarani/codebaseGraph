use crate::error::NativeError;
use crate::storage::direct::bundle::{checksum::validate_checksum, shadow::replace_with_shadow};
use crate::storage::direct::journal::{DirectPublishJournal, DirectPublishPhase};
use crate::storage::direct::DirectStore;

impl DirectStore {
    pub(super) fn replay_manifest(
        &self,
        journal: &mut DirectPublishJournal,
    ) -> Result<(), NativeError> {
        if journal.phase == DirectPublishPhase::DatabasePromoted {
            replace_with_shadow(&journal.manifest_candidate_path, &journal.manifest_path)?;
            verify_manifest(journal)?;
            journal.phase = DirectPublishPhase::ManifestPromoted;
            self.write_journal(journal)?;
        }
        verify_manifest(journal)
    }
}

fn verify_manifest(journal: &DirectPublishJournal) -> Result<(), NativeError> {
    validate_checksum(&journal.manifest_path, &journal.manifest_sha256, "manifest")
}
