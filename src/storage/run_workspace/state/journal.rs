mod advance;

use crate::error::NativeError;
use crate::storage::run_workspace::{RunJournal, RunPhase, RunWorkspace};
use std::fs;

impl RunWorkspace {
    pub(crate) fn journal(&self) -> Result<RunJournal, NativeError> {
        let text = fs::read_to_string(self.journal_path())?;
        Ok(serde_json::from_str(&text)?)
    }

    #[cfg(test)]
    pub(crate) fn register_candidate(
        &self,
        candidate_generation_id: String,
    ) -> Result<(), NativeError> {
        let mut journal = self.journal()?;
        journal.candidate_generation_id = Some(candidate_generation_id);
        journal.phase = RunPhase::Staged;
        self.write_journal(journal)
    }

    pub(in crate::storage::run_workspace) fn write_journal(
        &self,
        journal: RunJournal,
    ) -> Result<(), NativeError> {
        if let Some((registration, owner, mutation)) = self.registration() {
            let _ = registration.source_change(
                owner,
                mutation,
                journal.phase == RunPhase::Publishing,
                journal.phase == RunPhase::Published,
            );
        }
        self.write_metadata(&self.journal_path(), &journal)
    }
}

impl RunJournal {
    pub(in crate::storage) fn missing(name: &str) -> Self {
        Self {
            run_id: name.trim_start_matches("run-").to_string(),
            phase: RunPhase::CleanupPending,
            base_generation_id: None,
            candidate_generation_id: None,
            active_generation_id: None,
            last_error: Some("missing journal".to_string()),
        }
    }
}
