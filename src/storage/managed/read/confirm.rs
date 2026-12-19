use super::{ManagedReadSnapshot, ManagedStore};
use crate::storage::containment::ensure_registry_empty;
use crate::storage::locks::{try_open_existing_locked, LockMode};

impl ManagedStore {
    /// Keep the snapshot lease through this check. A busy publisher requires
    /// ordinary admission, never an acknowledgement against the old pointer.
    pub(crate) fn confirm_unchanged(&self, snapshot: &ManagedReadSnapshot) -> Result<bool, String> {
        let Some(writer) =
            try_open_existing_locked(&self.layout.writer_lock_path(), LockMode::Exclusive)
                .map_err(|e| e.to_string())?
        else {
            return Ok(false);
        };
        ensure_registry_empty(&self.layout.phase_workspace_root())?;
        // Read recovery may have deferred a Publishing journal while a
        // coordinated reader held state. Replay before trusting this pointer.
        self.recover_refresh_base(&writer, true)
            .map_err(|error| error.to_string())?;
        let active = self
            .read_active_with_shared_lock()
            .map_err(|e| e.to_string())?;
        Ok(active.is_some_and(|current| current.generation_id == snapshot.generation_id))
    }
}
