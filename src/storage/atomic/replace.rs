use super::{check_fault, staged, sync_dir, AtomicWriteFailure};
use crate::error::NativeError;
use std::{fs, path::Path};

pub(super) fn write(
    path: &Path,
    payload: &[u8],
    fault: AtomicWriteFailure,
) -> Result<(), NativeError> {
    let parent = path.parent().ok_or_else(|| {
        NativeError::InvalidInput(format!("path {} has no parent", path.display()))
    })?;
    fs::create_dir_all(parent)?;

    staged::publish(path, payload, || {
        check_fault(
            fault,
            AtomicWriteFailure::AfterFileSync,
            "injected atomic write failure after file sync",
        )
    })?;

    sync_dir(parent)?;
    check_fault(
        fault,
        AtomicWriteFailure::AfterRename,
        "injected atomic write failure after rename",
    )
}
