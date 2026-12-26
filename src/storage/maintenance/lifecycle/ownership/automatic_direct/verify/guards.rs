mod identity;

use super::{FixedControlError, FixedLockedFile, PreparedAutomaticDirect, RootedDirectory};
use {
    crate::storage::locks::LockMode,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::errors::changed,
};

impl PreparedAutomaticDirect {
    pub(super) fn verify_guards(
        &self,
        destination: &RootedDirectory,
        artifact: &RootedDirectory,
        writer: &FixedLockedFile,
        root_use: &FixedLockedFile,
    ) -> Result<(), FixedControlError> {
        if destination.identity() != self.destination
            || artifact.identity() != self.artifact
            || writer.mode() != LockMode::Exclusive
            || root_use.mode() != LockMode::Exclusive
        {
            return Err(changed());
        }
        self.verify_lock_identity(writer, root_use)
    }
}
