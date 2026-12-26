use std::fs;

use crate::error::NativeError;
use crate::storage::locks::{open_locked, LockMode};

use super::super::super::{invalid, REFERENCE_EPOCH_FILE};
use super::super::create::directory::CreatedRoot;
use super::ArtifactUseLease;

pub(super) fn open(root: CreatedRoot) -> Result<ArtifactUseLease, NativeError> {
    let use_path = root.path.join(".use.lock");
    if fs::symlink_metadata(root.path.join(REFERENCE_EPOCH_FILE)).is_ok()
        && fs::symlink_metadata(&use_path).is_err()
    {
        return Err(invalid("reference_use_lock_missing"));
    }
    let mode = if root.created {
        LockMode::Exclusive
    } else {
        LockMode::Shared
    };
    let lock = open_locked(use_path, mode)?;
    Ok(ArtifactUseLease::without_activity(
        root.path,
        root.identity,
        lock,
    ))
}
