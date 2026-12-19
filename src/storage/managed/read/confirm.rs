use super::{ManagedReadSnapshot, ManagedStore};
use crate::storage::containment::ensure_registry_empty;
use crate::storage::locks::{try_open_existing_locked, LockMode};

impl ManagedStore {
    /// Keep the snapshot lease through this check. A busy publisher requires
    /// ordinary admission, never an acknowledgement against the old pointer.
    pub(crate) fn confirm_unchanged(&self, snapshot: &ManagedReadSnapshot) -> Result<bool, String> {
        let Some(_writer) =
            try_open_existing_locked(&self.layout.writer_lock_path(), LockMode::Exclusive)
                .map_err(|e| e.to_string())?
        else {
            return Ok(false);
        };
        ensure_registry_empty(&self.layout.phase_workspace_root())?;
        let active = self
            .read_active_with_shared_lock()
            .map_err(|e| e.to_string())?;
        Ok(active.is_some_and(|current| current.generation_id == snapshot.generation_id))
    }
}
