use super::{ArtifactReferences, FixedControlScratch, ReferenceIssue};
use crate::storage::locks::{open_fixed_control, FixedControlError, FixedControlKind};
use std::{
    io,
    path::{Path, PathBuf},
};

pub(super) fn scan(
    evidence: &[PathBuf],
    scratch: &mut FixedControlScratch,
    result: &mut ArtifactReferences,
) -> Result<(), ReferenceIssue> {
    for path in evidence {
        if !absent(path, scratch)? {
            result.complete = false;
        }
    }
    Ok(())
}

fn absent(path: &Path, scratch: &mut FixedControlScratch) -> Result<bool, ReferenceIssue> {
    match open_fixed_control(path, FixedControlKind::File, false, scratch) {
        Ok(_) => Ok(false),
        Err(FixedControlError::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(_) => Err(ReferenceIssue::Unknown),
    }
}
