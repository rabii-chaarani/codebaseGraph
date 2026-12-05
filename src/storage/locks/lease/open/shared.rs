use super::{
    existing::open_existing_shared_coordination,
    protocol::{open_locked_inner, LockWait, OpenPolicy},
};
use crate::{
    error::NativeError,
    storage::locks::{LockMode, LockedFile},
};
use std::path::Path;

/// Existing readable shared coordination requires no write permission. Create
/// normally only when absent, never recreate a detached parent. A competing
/// creator may publish a read-only file before our create/open; retry that
/// existing file read-only instead of imposing unrelated write permission.
pub(crate) fn open_shared_coordination(path: &Path) -> Result<LockedFile, NativeError> {
    match open_existing_shared_coordination(path) {
        Ok(lease) => Ok(lease),
        Err(NativeError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            match open_locked_inner(
                path,
                LockMode::Shared,
                LockWait::Blocking,
                OpenPolicy::CreateFile,
            ) {
                Ok(lease) => Ok(lease),
                Err(create_error) => open_existing_shared_coordination(path).or(Err(create_error)),
            }
        }
        Err(error) => Err(error),
    }
}
