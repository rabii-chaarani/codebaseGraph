use super::{
    nonblocking::try_open_locked_inner,
    protocol::{open_locked_inner, LockWait, OpenPolicy},
};
use crate::{
    error::NativeError,
    storage::locks::{LockMode, LockedFile},
};
use std::path::Path;

/// Pure observation: never creates a missing parent or file.
pub(crate) fn try_open_existing_locked(
    path: &Path,
    mode: LockMode,
) -> Result<Option<LockedFile>, NativeError> {
    try_open_locked_inner(path, mode, OpenPolicy::ExistingReadWrite)
}

pub(crate) fn try_open_existing_shared_coordination(
    path: &Path,
) -> Result<Option<LockedFile>, NativeError> {
    try_open_locked_inner(path, LockMode::Shared, OpenPolicy::ExistingReadOnly)
}

pub(crate) fn open_existing_shared_coordination(path: &Path) -> Result<LockedFile, NativeError> {
    open_locked_inner(
        path,
        LockMode::Shared,
        LockWait::Blocking,
        OpenPolicy::ExistingReadOnly,
    )
}

pub(crate) fn open_existing_exclusive(path: &Path) -> Result<LockedFile, NativeError> {
    open_locked_inner(
        path,
        LockMode::Exclusive,
        LockWait::Blocking,
        OpenPolicy::ExistingReadWrite,
    )
}
