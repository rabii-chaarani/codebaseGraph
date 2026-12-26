use super::{changed, FixedControlError, FixedLockedFile, PreparedAutomaticDirect};
use {
    crate::storage::locks::file_identity,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::errors::native,
};

impl PreparedAutomaticDirect {
    pub(super) fn verify_lock_identity(
        &self,
        writer: &FixedLockedFile,
        root_use: &FixedLockedFile,
    ) -> Result<(), FixedControlError> {
        if file_identity(writer.file()).map_err(native)? != self.writer
            || file_identity(root_use.file()).map_err(native)? != self.use_lock
            || !root_use.matches_fixed_header(&self.header)?
        {
            return Err(changed());
        }
        Ok(())
    }
}
