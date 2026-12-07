use crate::{
    error::NativeError,
    storage::locks::{LockMode, LockedFile},
};
use fs2::FileExt;

impl LockedFile {
    /// Windows LockFileEx layers locks rather than atomically converting them.
    /// Fresh creation is durable before this gap and no producer effect has
    /// started; reacquire Shared and revalidate the current stable inode.
    pub(crate) fn share_after_creation(mut self) -> Result<Self, NativeError> {
        if self.mode != LockMode::Exclusive || !self.companions.is_empty() {
            return Err(NativeError::InvalidInput(
                "coordination_creation_mode_mismatch".into(),
            ));
        }
        let file = self
            .file
            .as_ref()
            .ok_or_else(|| NativeError::InvalidInput("released lock".into()))?;
        #[cfg(windows)]
        FileExt::unlock(file)?;
        FileExt::lock_shared(file)?;
        self.mode = LockMode::Shared;
        if !self.is_current()? {
            return Err(NativeError::InvalidInput(
                "coordination_creation_changed".into(),
            ));
        }
        Ok(self)
    }
}
