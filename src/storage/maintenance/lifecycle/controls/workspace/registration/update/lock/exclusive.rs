use super::{invalid_control_io, LockMode, NativeError, WorkspaceRegistration};
use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::workspace::writers;

pub(in super::super) fn writers(
    registration: &WorkspaceRegistration,
    mode: LockMode,
) -> Result<Option<FixedLockedFile>, NativeError> {
    if mode != LockMode::Exclusive {
        return Ok(None);
    }
    let directory = RootedDirectory::open_readonly_root(
        &registration.startup.root,
        registration.startup.scope.root,
    )?;
    let file = directory.open_existing(b".workspace-writers.lock")?;
    let lock = FixedLockedFile::try_lock(file, LockMode::Exclusive)
        .map_err(|_| invalid_control_io())?
        .ok_or_else(invalid_control_io)?;
    if !writers::matches(&lock, &registration.startup.scope)? {
        return Err(invalid_control_io().into());
    }
    crate::storage::run_workspace::ensure_persisted_cleanup_allowed(&registration.startup.root)?;
    crate::storage::containment::ensure_retired_registry_empty(&registration.startup.root)
        .map_err(NativeError::InvalidInput)?;
    Ok(Some(lock))
}
