mod persist;

use crate::{
    error::NativeError,
    storage::locks::{LockMode, LockedFile},
};

impl LockedFile {
    /// Called only by the genuine fresh-root creator, or a future explicit
    /// controlled-migration operation, while owning actual EXCLUSIVE exclusion.
    /// Mere file emptiness, ordinary use and observational checks never call it.
    pub(crate) fn initialize_creation_incarnation(
        &self,
        incarnation: [u8; 32],
    ) -> Result<(), NativeError> {
        if self.mode != LockMode::Exclusive || !self.is_current()? {
            return Err(NativeError::InvalidInput(
                "coordination_creation_not_exclusive".into(),
            ));
        }
        let file = self
            .file
            .as_ref()
            .ok_or_else(|| NativeError::InvalidInput("released lock".into()))?;
        persist::write_creation_header(file, incarnation)?;
        if !self.is_current()? {
            return Err(NativeError::InvalidInput(
                "coordination_creation_changed".into(),
            ));
        }
        Ok(())
    }
}
