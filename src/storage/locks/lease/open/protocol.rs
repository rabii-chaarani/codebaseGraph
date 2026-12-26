use super::handles;
use crate::{
    error::NativeError,
    storage::locks::{native_lock, LockMode, LockedFile},
};
use std::{fs::File, path::Path};

#[derive(Clone, Copy)]
pub(super) enum OpenPolicy {
    CreateParents,
    CreateFile,
    ExistingReadWrite,
    ExistingReadOnly,
}

pub(super) fn open_locked_inner(
    path: &Path,
    mode: LockMode,
    policy: OpenPolicy,
) -> Result<LockedFile, NativeError> {
    let (file, parent) = prepare(path, policy)?;
    native_lock::acquire(&file, mode)?;
    parent.verify_locked_entry(path, &file)?;
    Ok(LockedFile::from_locked(path, file, mode))
}

pub(super) fn prepare(
    path: &Path,
    policy: OpenPolicy,
) -> Result<(File, handles::ParentSnapshot<'_>), NativeError> {
    let parent = handles::snapshot_parent(path, policy)?;
    let file = handles::open_file(path, policy)?;
    #[cfg(test)]
    crate::storage::locks::lease::before_lock::run_hook();
    Ok((file, parent))
}
