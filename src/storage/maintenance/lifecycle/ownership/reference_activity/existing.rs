use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{
    open_existing_exclusive, open_existing_shared_coordination, try_open_existing_locked, LockMode,
    LockedFile,
};

pub(in crate::storage::maintenance::lifecycle::ownership) fn lock(
    path: &Path,
    mode: LockMode,
    nonblocking: bool,
) -> Result<Option<LockedFile>, NativeError> {
    if nonblocking {
        return try_open_existing_locked(path, mode);
    }
    // Existing-only handles ensure no missing epoch controls are repaired.
    match mode {
        LockMode::Shared => open_existing_shared_coordination(path).map(Some),
        LockMode::Exclusive => open_existing_exclusive(path).map(Some),
    }
}
