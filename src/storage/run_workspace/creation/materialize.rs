use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use crate::storage::run_workspace::{RunJournal, RunPhase, RunWorkspace};
use std::fs;

impl RunWorkspace {
    pub(super) fn initialize_contents(
        &self,
        domain: Option<&ReferenceDomain>,
        base_generation_id: Option<String>,
    ) -> Result<(), NativeError> {
        if let Some(domain) = domain {
            self.write_reference_scope(domain)?;
        }
        self.write_journal(RunJournal {
            run_id: self.run_id.clone(),
            phase: RunPhase::Created,
            base_generation_id,
            candidate_generation_id: None,
            active_generation_id: None,
            last_error: None,
        })?;
        fs::create_dir_all(self.staging_root())?;
        fs::create_dir_all(self.candidate_root())?;
        Ok(())
    }
}
