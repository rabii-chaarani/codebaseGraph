use super::DirectPublishJournal;
use crate::error::NativeError;
use crate::storage::direct::DirectStore;
use crate::storage::layout::sidecars::DIRECT_DB_SIDECAR_SUFFIXES;

impl DirectStore {
    pub(in crate::storage::direct) fn validate_journal_destinations(
        &self,
        journal: &DirectPublishJournal,
    ) -> Result<(), NativeError> {
        if journal.db_path != self.layout.db_path()
            || journal.manifest_path != self.layout.manifest_path()
        {
            return Err(NativeError::InvalidInput(
                "direct publish journal does not match this store's configured destinations"
                    .to_string(),
            ));
        }
        Ok(())
    }

    pub(in crate::storage::direct) fn validate_journal_sources(
        &self,
        journal: &DirectPublishJournal,
    ) -> Result<(), NativeError> {
        if journal.db_candidate_path != self.layout.db_candidate_path()
            || journal.manifest_candidate_path != self.layout.manifest_candidate_path()
            || journal
                .sidecar_sha256
                .keys()
                .any(|suffix| !DIRECT_DB_SIDECAR_SUFFIXES.contains(&suffix.as_str()))
        {
            return Err(NativeError::InvalidInput(
                "direct publish journal contains unexpected candidate paths or sidecars"
                    .to_string(),
            ));
        }
        Ok(())
    }
}
