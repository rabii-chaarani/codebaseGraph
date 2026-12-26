use super::{FixedLockedFile, RootedDirectory};
use crate::error::NativeError;
use crate::storage::locks::LockMode;
use {
    crate::storage::maintenance::lifecycle::controls::invalid_control_io,
    crate::storage::maintenance::lifecycle::controls::WorkspaceBinding,
};

pub(super) use super::super::super::writers::matches;

pub(super) fn lock(
    directory: &RootedDirectory,
    scope: &WorkspaceBinding,
) -> Result<Option<FixedLockedFile>, NativeError> {
    let file = directory.open_existing(b".workspace-writers.lock")?;
    let writers = FixedLockedFile::try_lock(file, LockMode::Shared)
        .map_err(|_| invalid_control_io())?
        .ok_or_else(invalid_control_io)?;
    if matches(&writers, scope)? {
        Ok(Some(writers))
    } else {
        Ok(None)
    }
}
