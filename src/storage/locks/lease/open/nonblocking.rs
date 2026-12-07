use super::protocol::{open_locked_inner, LockWait, OpenPolicy};
use crate::{
    error::NativeError,
    storage::locks::lease::{is_lock_contended, LockMode, LockedFile},
};
use std::path::Path;

pub(super) fn try_open_locked_inner(
    path: &Path,
    mode: LockMode,
    policy: OpenPolicy,
) -> Result<Option<LockedFile>, NativeError> {
    match open_locked_inner(path, mode, LockWait::Nonblocking, policy) {
        Ok(locked) => Ok(Some(locked)),
        Err(NativeError::Io(error)) if is_lock_contended(&error) => Ok(None),
        Err(other) => Err(other),
    }
}
