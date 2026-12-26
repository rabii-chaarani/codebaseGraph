use crate::error::NativeError;
use crate::storage::direct::bundle::shadow::shadow_path;
use crate::storage::direct::filesystem::{durability::sync_parent, remove_if_safe_if_present};
use crate::storage::direct::DirectStore;
use std::{fs, path::Path};

impl DirectStore {
    pub(in crate::storage::direct) fn remove_journal_and_shadows(&self) -> Result<(), NativeError> {
        self.ensure_publication_registry_empty()?;
        let journal_path = self.layout.journal_path();
        if journal_path.exists() {
            fs::remove_file(&journal_path)?;
            sync_parent(&journal_path)?;
        }
        cleanup_shadow_set(self.layout.db_path())?;
        cleanup_shadow_set(self.layout.manifest_path())
    }
}

fn cleanup_shadow_set(path: &Path) -> Result<(), NativeError> {
    remove_if_safe_if_present(&shadow_path(path))
}
