use super::*;
pub(super) fn same_file_bytes(existing: &File, candidate: &File) -> Result<bool, NativeError> {
    use crate::storage::locks::{FixedControlKind, FixedFileStamp};
    let invalid =
        || NativeError::InvalidInput("artifact_equality_source_changed_or_aliased".into());
    let old = FixedFileStamp::capture(existing, FixedControlKind::File).map_err(|_| invalid())?;
    let new = FixedFileStamp::capture(candidate, FixedControlKind::File).map_err(|_| invalid())?;
    if old.len() != new.len() {
        return Ok(false);
    }

    if !super::contents::equal_contents(existing, candidate)? {
        return Ok(false);
    }
    old.recheck(existing).map_err(|_| invalid())?;
    new.recheck(candidate).map_err(|_| invalid())?;
    Ok(true)
}
