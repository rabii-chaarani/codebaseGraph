use super::{NativeError, ParentSnapshot, Path};
use crate::storage::locks::{
    file_identity, file_link_count, identity::regular_unaliased, path_identity,
};
use std::fs::File;

impl ParentSnapshot<'_> {
    pub(in crate::storage::locks::lease::open) fn verify_locked_entry(
        &self,
        path: &Path,
        file: &File,
    ) -> Result<(), NativeError> {
        if self.identity != path_identity(self.path)?
            || file_identity(file)? != path_identity(path)?
            || file_link_count(file)? != 1
            || !regular_unaliased(path)?
        {
            return Err(NativeError::InvalidInput(format!(
                "lock_identity_changed: {}",
                path.display()
            )));
        }
        Ok(())
    }
}
