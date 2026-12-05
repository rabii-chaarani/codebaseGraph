use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::error::NativeError;

use super::super::super::super::REFERENCE_EPOCH_FILE;
use super::{ReferenceActivity, ReferenceMutation};

pub(super) fn untracked(
    root: &Path,
    error: NativeError,
) -> Result<ReferenceMutation<'static>, NativeError> {
    // An unreadable root remains usable as untracked only when the epoch
    // itself is absent. A failed coordination open must not revive coverage.
    if !matches!(fs::symlink_metadata(root.join(REFERENCE_EPOCH_FILE)), Err(ref probe) if probe.kind() == ErrorKind::NotFound)
    {
        return Err(error);
    }
    Ok(ReferenceMutation {
        _root_use: None,
        activity: ReferenceActivity::untracked("reference_root_unverifiable"),
        borrowed_root_use: None,
    })
}
