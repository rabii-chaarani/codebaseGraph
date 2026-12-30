use super::{File, LockMode, LockedFile};
#[cfg(test)]
use crate::storage::locks::native_lock;
use crate::{
    error::NativeError,
    storage::locks::{file_identity, FileIdentity},
};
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

    #[cfg(test)]
    pub(crate) fn finish_direct_read(mut self) -> Result<Self, NativeError> {
        let file = self.file.as_ref().ok_or_else(|| {
            NativeError::InvalidInput(format!(
                "lock {} has already been released",
                self.path.display()
            ))
        })?;
        self.mode = native_lock::finish_direct_read(file)?;
        Ok(self)
    }
}

impl LockedFile {
    /// Recovery has finished. Keep the destination writer, but do not
    /// mistake its own temporary shared reader guards for old processes.
    pub(crate) fn release_recovery_guards(&mut self) {
        self.companions.clear();
    }
}
