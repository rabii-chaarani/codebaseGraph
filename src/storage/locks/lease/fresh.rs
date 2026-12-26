use super::super::native_lock;
use super::{LockMode, LockedFile};
use crate::{
    error::NativeError,
    storage::locks::{path_identity, RootedDirectory},
};
use std::path::Path;

/// Genuine namespace creation, used by owned workspace factories. Existing
/// coordination names are never adopted merely because their file is empty.
pub(crate) fn create_new_coordination_in(
    root: &RootedDirectory,
    name: &[u8],
    path: &Path,
) -> Result<LockedFile, NativeError> {
    if path.file_name().map(|n| n.as_encoded_bytes()) != Some(name)
        || path.parent().map(path_identity).transpose()? != Some(root.identity())
    {
        return Err(NativeError::InvalidInput(
            "fresh coordination parent mismatch".into(),
        ));
    }
    let file = root.create_new(name)?;
    native_lock::acquire(&file, LockMode::Exclusive)?;
    let lock = LockedFile::from_locked(path, file, LockMode::Exclusive);
    if !lock.is_current()? {
        return Err(NativeError::InvalidInput(
            "fresh coordination changed".into(),
        ));
    }
    Ok(lock)
}
