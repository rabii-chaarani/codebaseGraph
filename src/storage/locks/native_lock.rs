//! Native lock operations. fs2 supplies the platform selection for acquisition.
mod contention;
pub(super) use contention::classify;
#[cfg(test)]
pub(crate) use contention::is_lock_contended;

use super::LockMode;
use fs2::FileExt;
use std::{fs::File, io};

#[derive(Debug, Eq, PartialEq)]
pub(in crate::storage) enum LockAttempt {
    Acquired,
    Contended,
}

pub(super) fn acquire(file: &File, mode: LockMode) -> io::Result<()> {
    match mode {
        LockMode::Shared => FileExt::lock_shared(file),
        LockMode::Exclusive => FileExt::lock_exclusive(file),
    }
}

pub(in crate::storage) fn try_acquire(file: &File, mode: LockMode) -> io::Result<LockAttempt> {
    classify(match mode {
        LockMode::Shared => FileExt::try_lock_shared(file),
        LockMode::Exclusive => FileExt::try_lock_exclusive(file),
    })
}

pub(super) fn release(file: &File) -> io::Result<()> {
    FileExt::unlock(file)
}

#[cfg_attr(windows, path = "native_lock/windows.rs")]
#[cfg_attr(unix, path = "native_lock/unix.rs")]
mod platform;
#[cfg(test)]
pub(super) use platform::finish_direct_read;
pub(super) use platform::share_after_creation;
