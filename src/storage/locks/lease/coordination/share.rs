use crate::storage::locks::native_lock;
use crate::{
    error::NativeError,
    storage::locks::{LockMode, LockedFile},
};

impl LockedFile {
    /// Revalidate identity after the platform-specific creation transition.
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
        self.mode = native_lock::share_after_creation(file)?;
        if !self.is_current()? {
            return Err(NativeError::InvalidInput(
                "coordination_creation_changed".into(),
            ));
        }
        Ok(self)
    }
}
