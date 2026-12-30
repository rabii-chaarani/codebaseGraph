use super::{LockMode, LockedFile, NativeError, WorkspaceRegistration};
use crate::storage::locks::try_open_existing_locked;
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

mod exclusive;

pub(super) use exclusive::writers;

#[derive(Debug)]
struct GateBusy;

impl std::fmt::Display for GateBusy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("workspace gate is busy")
    }
}

impl std::error::Error for GateBusy {}

fn busy() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::WouldBlock, GateBusy)
}

impl WorkspaceRegistration {
    pub(in super::super) fn gate_busy(error: &NativeError) -> bool {
        matches!(error, NativeError::Io(io) if io.get_ref().is_some_and(|cause| cause.is::<GateBusy>()))
    }
}

pub(super) fn gate(
    registration: &WorkspaceRegistration,
    mode: LockMode,
) -> Result<LockedFile, NativeError> {
    Ok(try_open_existing_locked(&registration.startup.gate, mode)?.ok_or_else(busy)?)
}
