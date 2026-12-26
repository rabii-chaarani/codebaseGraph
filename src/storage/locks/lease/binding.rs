use super::{LockMode, LockedFile};
use crate::{
    error::NativeError,
    storage::locks::{file_identity, file_link_count, identity::regular_unaliased, path_identity},
};
use std::path::Path;

impl LockedFile {
    /// Verify actual held ownership, including lock inode replacement. Labels
    /// and paths supplied by callers never constitute ownership on their own.
    pub(crate) fn verifies(&self, path: &Path, mode: LockMode) -> Result<bool, NativeError> {
        let Some(file) = &self.file else {
            return Ok(false);
        };
        Ok(self.path == path
            && self.mode == mode
            && file_identity(file)? == path_identity(path)?
            && file_link_count(file)? == 1
            && regular_unaliased(path)?)
    }

    pub(crate) fn is_current(&self) -> Result<bool, NativeError> {
        self.verifies(&self.path, self.mode)
    }
}
