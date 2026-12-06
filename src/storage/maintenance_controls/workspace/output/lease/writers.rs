use super::{FixedLockedFile, RootedDirectory};
use crate::error::NativeError;
use crate::storage::locks::{encode_coordination_incarnation, file_identity, LockMode};
use crate::storage::maintenance_controls::{invalid_control_io, WorkspaceBinding};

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

pub(super) fn matches(
    writers: &FixedLockedFile,
    scope: &WorkspaceBinding,
) -> Result<bool, NativeError> {
    Ok(file_identity(writers.file())? == scope.writers
        && writers
            .matches_fixed_header(&encode_coordination_incarnation(scope.nonce))
            .map_err(|_| invalid_control_io())?)
}
