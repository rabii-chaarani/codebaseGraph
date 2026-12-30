use super::{fs, DirectStore, NativeError};
use std::{
    io,
    path::{Path, PathBuf},
};

impl DirectStore {
    // A rotated WAL belongs to an interrupted checkpoint. It is never a
    // publication member and cannot be adopted by a later writer by name.
    pub(in crate::storage::direct) fn checkpoint_path(&self) -> PathBuf {
        let mut name = self.layout.db_candidate_path().into_os_string();
        name.push(".wal.checkpoint");
        name.into()
    }

    pub(in crate::storage::direct) fn require_unjournaled(&self) -> Result<(), NativeError> {
        require_absent(&self.layout.journal_path())
    }

    pub(in crate::storage::direct) fn require_clear_checkpoint(&self) -> Result<(), NativeError> {
        require_absent(&self.checkpoint_path())
    }
}

fn require_absent(path: &Path) -> Result<(), NativeError> {
    match fs::symlink_metadata(path) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.into()),
        Ok(_) => Err(NativeError::InvalidInput(format!(
            "preserving pending Direct recovery evidence: {}",
            path.display()
        ))),
    }
}

impl DirectStore {
    /// Noncreating residue diagnostic; uncertainty keeps optional cleanup pending.
    pub(crate) fn candidate_cleanup_pending(&self) -> bool {
        if self.require_clear_checkpoint().is_err() {
            return true;
        }
        self.layout.candidate_paths().iter().any(|path| {
            !matches!(fs::symlink_metadata(path),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound)
        })
    }
}
