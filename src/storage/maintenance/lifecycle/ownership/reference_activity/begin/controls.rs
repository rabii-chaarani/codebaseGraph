use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{LockMode, LockedFile};

use super::super::super::{REFERENCE_ACTIVITY_FILE, REFERENCE_EPOCH_FILE, REFERENCE_SERIAL_FILE};

use super::super::existing;

pub(super) struct Guards {
    pub(super) serial: LockedFile,
    pub(super) activity: LockedFile,
}

pub(super) fn epoch_exists(root: &Path) -> Result<bool, NativeError> {
    match fs::symlink_metadata(root.join(REFERENCE_EPOCH_FILE)) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
        Ok(_) => Ok(true),
    }
}

pub(super) fn open(root: &Path, nonblocking: bool) -> Result<Option<Guards>, NativeError> {
    let Some(activity) = existing::lock(
        &root.join(REFERENCE_ACTIVITY_FILE),
        LockMode::Shared,
        nonblocking,
    )?
    else {
        return Ok(None);
    };
    let Some(serial) = existing::lock(
        &root.join(REFERENCE_SERIAL_FILE),
        LockMode::Exclusive,
        nonblocking,
    )?
    else {
        return Ok(None);
    };
    Ok(Some(Guards { activity, serial }))
}
