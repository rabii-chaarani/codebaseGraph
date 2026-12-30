#[cfg(test)]
use super::transaction::PublicationMode;
use super::PublicationFailure;
use crate::error::NativeError;
use crate::storage::containment::ensure_registry_empty;
#[cfg(test)]
use crate::storage::locks::LockMode;
#[cfg(test)]
use crate::storage::managed::reports::ManagedJanitorReport;
use crate::storage::managed::ManagedStore;
#[cfg(test)]
use crate::storage::run_workspace::RunWorkspace;

impl ManagedStore {
    #[cfg(test)]
    pub(in crate::storage::managed) fn publish_candidate_inner_typed(
        &self,
        workspace: &RunWorkspace,
        candidate_id: &str,
    ) -> Result<ManagedJanitorReport, PublicationFailure> {
        self.verify_publication_registry()?;
        let _state = self
            .open_state_lock(LockMode::Exclusive)
            .map_err(PublicationFailure::before)?;
        let mut active = self
            .read_active_generation()
            .map_err(PublicationFailure::before)?;
        let journal = workspace.journal().map_err(PublicationFailure::before)?;
        self.finish_run_transaction_locked(
            &journal,
            workspace.root(),
            &mut active,
            PublicationMode::Publish,
        )?;
        // No optional predecessor marker/removal occurs before the API proves
        // native coherence. Its NativeVerifiedGeneration capability is the
        // sole production entry to new Origin/FINAL disposition.
        let report = ManagedJanitorReport::complete();
        debug_assert_eq!(
            active.as_ref().map(|a| a.generation_id.as_str()),
            Some(candidate_id)
        );
        Ok(report)
    }

    pub(super) fn verify_publication_registry(&self) -> Result<(), PublicationFailure> {
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(|error| PublicationFailure::before(NativeError::InvalidInput(error)))
    }
}
