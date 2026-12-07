use super::ManagedLayout;
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease;
use std::{fs, path::Path};

impl ManagedLayout {
    /// Create the directory layout in the same order used by store startup.
    pub(crate) fn ensure_roots(&self) -> Result<(), NativeError> {
        for root in [
            self.storage_root().to_path_buf(),
            self.generations_root(),
            self.runs_root(),
        ] {
            ensure_real_directory(&root)?;
        }
        ArtifactUseLease::ensure_root(&self.artifacts_root())?;
        Ok(())
    }
}

fn ensure_real_directory(root: &Path) -> Result<(), NativeError> {
    fs::create_dir_all(root)?;
    let metadata = fs::symlink_metadata(root)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(NativeError::InvalidInput(format!(
            "managed storage path must be a real directory: {}",
            root.display()
        )));
    }
    Ok(())
}
