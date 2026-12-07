use super::DirectPublishJournal;
use crate::error::NativeError;
use crate::storage::atomic::write_json_atomically;
#[cfg(test)]
use crate::storage::direct::faults;
use crate::storage::direct::{filesystem::ensure_regular_file, DirectStore};
use std::fs;

impl DirectStore {
    pub(in crate::storage::direct) fn write_journal(
        &self,
        journal: &DirectPublishJournal,
    ) -> Result<(), NativeError> {
        #[cfg(test)]
        faults::check(&faults::Point::BeforeCheckpoint(journal.phase.clone()))?;
        write_json_atomically(&self.layout.journal_path(), journal)
    }

    pub(in crate::storage::direct) fn read_replay_journal(
        &self,
    ) -> Result<DirectPublishJournal, NativeError> {
        let journal_path = self.layout.journal_path();
        ensure_regular_file(&journal_path)?;
        let text = fs::read_to_string(journal_path)?;
        let journal = serde_json::from_str(&text)?;
        self.validate_journal_destinations(&journal)?;
        self.validate_journal_sources(&journal)?;
        Ok(journal)
    }
}
