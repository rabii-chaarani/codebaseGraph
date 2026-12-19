mod contents;
pub(super) use self::contents::prelease_directory_is_empty;

use super::{retired::retire_lifecycle, LifecycleProbe};
use crate::storage::locks::{try_acquire, LockAttempt, LockMode};
use std::{fs::OpenOptions, path::Path};

pub(super) fn resolve_missing_lease(path: &Path, mode: LifecycleProbe) -> Result<bool, String> {
    match mode {
        LifecycleProbe::Retire => retire_prelease_startup(path),
        LifecycleProbe::VerifyRetired => Ok(false),
    }
}

fn retire_prelease_startup(path: &Path) -> Result<bool, String> {
    if !prelease_directory_is_empty(path, false) {
        return Ok(false);
    }
    let lease = match OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(path.join("lease"))
    {
        Ok(lease) => lease,
        Err(_) => return Ok(false),
    };
    if !matches!(
        try_acquire(&lease, LockMode::Exclusive),
        Ok(LockAttempt::Acquired)
    ) || !prelease_directory_is_empty(path, true)
    {
        return Ok(false);
    }
    retire_lifecycle(path)?;
    Ok(true)
}
