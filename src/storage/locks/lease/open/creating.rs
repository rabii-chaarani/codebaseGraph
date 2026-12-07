use super::{
    nonblocking::try_open_locked_inner,
    protocol::{open_locked_inner, LockWait, OpenPolicy},
};
use crate::{
    error::NativeError,
    storage::locks::{LockMode, LockedFile},
};
use std::path::Path;

pub(crate) fn open_locked(
    path: impl AsRef<Path>,
    mode: LockMode,
) -> Result<LockedFile, NativeError> {
    open_locked_inner(
        path.as_ref(),
        mode,
        LockWait::Blocking,
        OpenPolicy::CreateParents,
    )
}

pub(crate) fn try_open_locked(
    path: impl AsRef<Path>,
    mode: LockMode,
) -> Result<Option<LockedFile>, NativeError> {
    try_open_locked_inner(path.as_ref(), mode, OpenPolicy::CreateParents)
}

pub(crate) fn try_open_locked_in_existing_parent(
    path: impl AsRef<Path>,
    mode: LockMode,
) -> Result<Option<LockedFile>, NativeError> {
    try_open_locked_inner(path.as_ref(), mode, OpenPolicy::CreateFile)
}
