use super::super::super::super::super::locks::{try_open_existing_locked, LockMode, LockedFile};
use super::super::super::super::addresses::GATE;
use crate::error::NativeError;
use std::io::ErrorKind;
use std::path::Path;

pub(in crate::storage::maintenance_legacy_guard::usage::primary) fn shared_gate(
    parent: &Path,
) -> Result<Option<LockedFile>, NativeError> {
    let path = parent.join(std::str::from_utf8(GATE).unwrap());
    match try_open_existing_locked(&path, LockMode::Shared) {
        Ok(Some(gate)) => Ok(Some(gate)),
        Ok(None) => Err(NativeError::InvalidInput(
            "legacy source transition is busy".into(),
        )),
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
