mod persisted;

pub(in crate::storage) use self::persisted::ensure_persisted_cleanup_allowed;

use crate::error::NativeError;
use crate::storage::run_workspace::RunWorkspace;
#[cfg(test)]
use std::path::PathBuf;

impl RunWorkspace {
    #[cfg(test)]
    pub(crate) fn set_cleanup_barrier(&mut self, root: PathBuf) -> Result<(), NativeError> {
        // Keep the in-memory guard even if persistence fails: Drop must retain
        // this run while its unknown phase can still own candidate files.
        self.cleanup_barrier = Some(root.clone());
        // Direct destinations retain their spelling for journal/lock keys.
        // Anchor only this derived private path so later janitors do not
        // reinterpret it relative to a different process working directory.
        let root = if root.is_absolute() {
            root
        } else {
            std::env::current_dir()?.join(root)
        };
        self.cleanup_barrier = Some(root.clone());
        self.write_metadata(&self.root.join("cleanup-barrier.json"), &root)
    }

    pub(in crate::storage::run_workspace) fn ensure_cleanup_allowed(
        &self,
    ) -> Result<(), NativeError> {
        if let Some(root) = &self.cleanup_barrier {
            crate::storage::containment::ensure_registry_empty(root)
                .map_err(NativeError::InvalidInput)?;
        }
        ensure_persisted_cleanup_allowed(&self.root)?;
        Ok(())
    }
}
