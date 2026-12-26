use super::protocol::{prepare, OpenPolicy};
use crate::{
    error::NativeError,
    storage::locks::{
        native_lock::{try_acquire, LockAttempt},
        LockMode, LockedFile,
    },
};
use std::path::Path;

pub(super) fn try_open_locked_inner(
    path: &Path,
    mode: LockMode,
    policy: OpenPolicy,
) -> Result<Option<LockedFile>, NativeError> {
    let (file, parent) = prepare(path, policy)?;
    if try_acquire(&file, mode)? == LockAttempt::Contended {
        return Ok(None);
    }
    parent.verify_locked_entry(path, &file)?;
    Ok(Some(LockedFile::from_locked(path, file, mode)))
}
