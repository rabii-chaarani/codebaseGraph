use super::DirectStore;
use crate::error::NativeError;
use crate::storage::containment::ensure_registry_empty;
use {
    crate::storage::maintenance::lifecycle::ownership::register_direct_pair,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

impl DirectStore {
    pub(super) fn recover_with_lock(&self) -> Result<(), NativeError> {
        self.ensure_publication_registry_empty()?;
        if !self.layout.journal_path().exists() {
            return Ok(());
        }
        // Unlike an ordinary committed read, replay mutates the destination.
        // Preserve strict producer registration before any recovery effects.
        register_direct_pair(&self.layout)?;
        let domain = ReferenceDomain::direct(&self.layout)?;
        let _mutation = ReferenceMutation::begin_in_domain(&domain)?;
        let journal = self.read_replay_journal()?;
        self.resume_publish(journal)?;
        self.remove_journal_and_shadows()
    }

    pub(super) fn ensure_publication_registry_empty(&self) -> Result<(), NativeError> {
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(NativeError::InvalidInput)
    }
}
