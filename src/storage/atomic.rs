mod directory;
mod native;
mod optional;
pub(super) use optional::missing_as_none;
mod replace;
mod staged;

#[cfg(test)]
mod tests;

pub(crate) use directory::sync_dir;
#[cfg(test)]
pub(crate) use staged::create_new_file;

use crate::error::NativeError;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AtomicWriteFailure {
    None,
    AfterFileSync,
    AfterRename,
}

fn check_fault(
    fault: AtomicWriteFailure,
    checkpoint: AtomicWriteFailure,
    message: &'static str,
) -> Result<(), NativeError> {
    if fault == checkpoint {
        return Err(NativeError::Io(std::io::Error::other(message)));
    }
    Ok(())
}

pub(crate) fn write_json_atomically<T: Serialize>(
    path: &Path,
    value: &T,
) -> Result<(), NativeError> {
    write_json_atomically_with_fault(path, value, AtomicWriteFailure::None)
}

pub(crate) fn write_bytes_atomically(path: &Path, payload: &[u8]) -> Result<(), NativeError> {
    replace::write(path, payload, AtomicWriteFailure::None)
}

pub(crate) fn write_json_atomically_with_fault<T: Serialize>(
    path: &Path,
    value: &T,
    fault: AtomicWriteFailure,
) -> Result<(), NativeError> {
    let mut payload = serde_json::to_vec_pretty(value)?;
    payload.push(b'\n');
    replace::write(path, &payload, fault)
}

pub(super) fn parent(path: &Path) -> Result<&Path, NativeError> {
    path.parent()
        .ok_or_else(|| NativeError::InvalidInput(format!("path {} has no parent", path.display())))
}
