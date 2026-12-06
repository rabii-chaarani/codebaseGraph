use super::{LockMode, LockedFile, NativeError, WorkspaceRegistration};
use crate::storage::locks::try_open_existing_locked;
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

mod exclusive;

pub(super) use exclusive::writers;

pub(super) fn gate(
    registration: &WorkspaceRegistration,
    mode: LockMode,
) -> Result<LockedFile, NativeError> {
    Ok(try_open_existing_locked(&registration.startup.gate, mode)?
        .ok_or_else(invalid_control_io)?)
}
