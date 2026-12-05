use super::{File, LockMode, LockedFile};
use crate::{
    error::NativeError,
    storage::locks::{file_identity, FileIdentity},
};
use fs2::FileExt;
use std::path::Path;

impl LockedFile {
    pub(super) fn from_locked(path: &Path, file: File, mode: LockMode) -> Self {
        Self {
            path: path.to_owned(),
            file: Some(file),
            mode,
            companions: Vec::new(),
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn mode(&self) -> LockMode {
        self.mode
    }
    pub(crate) fn retain(&mut self, companion: LockedFile) {
        self.companions.push(companion);
    }

    pub(crate) fn identity(&self) -> Result<FileIdentity, NativeError> {
        file_identity(
            self.file
                .as_ref()
                .ok_or_else(|| NativeError::InvalidInput("released lock".into()))?,
        )
    }

    pub(crate) fn relock_shared(mut self) -> Result<Self, NativeError> {
        let file = self.file.as_ref().ok_or_else(|| {
            NativeError::InvalidInput(format!(
                "lock {} has already been released",
                self.path.display()
            ))
        })?;
        FileExt::lock_shared(file)?;
        self.mode = LockMode::Shared;
        Ok(self)
    }
}
