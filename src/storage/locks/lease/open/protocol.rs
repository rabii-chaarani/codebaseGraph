use super::handles;
use crate::{
    error::NativeError,
    storage::locks::{LockMode, LockedFile},
};
use fs2::FileExt;
use std::path::Path;
use std::{fs::File, io};

#[derive(Clone, Copy)]
pub(super) enum OpenPolicy {
    CreateParents,
    CreateFile,
    ExistingReadWrite,
    ExistingReadOnly,
}

#[derive(Clone, Copy)]
pub(super) enum LockWait {
    Blocking,
    Nonblocking,
}

pub(super) fn open_locked_inner(
    path: &Path,
    mode: LockMode,
    wait: LockWait,
    policy: OpenPolicy,
) -> Result<LockedFile, NativeError> {
    let parent = handles::snapshot_parent(path, policy)?;
    let file = handles::open_file(path, policy)?;
    #[cfg(test)]
    crate::storage::locks::lease::before_lock::run_hook();
    acquire(&file, mode, wait)?;
    parent.verify_locked_entry(path, &file)?;
    Ok(LockedFile::from_locked(path, file, mode))
}

fn acquire(file: &File, mode: LockMode, wait: LockWait) -> io::Result<()> {
    match (mode, wait) {
        (LockMode::Shared, LockWait::Blocking) => FileExt::lock_shared(file),
        (LockMode::Exclusive, LockWait::Blocking) => FileExt::lock_exclusive(file),
        (LockMode::Shared, LockWait::Nonblocking) => FileExt::try_lock_shared(file),
        (LockMode::Exclusive, LockWait::Nonblocking) => FileExt::try_lock_exclusive(file),
    }
}
