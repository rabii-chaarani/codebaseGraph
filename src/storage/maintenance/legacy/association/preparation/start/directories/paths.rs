use crate::storage::maintenance::legacy::association::{
    fixed, CleanupMemory, File, FileIdentity, FixedControlKind, FixedFileStamp, LegacyIssue, Path,
};

use crate::storage::locks::{open_fixed_control, FixedControlScratch};

pub(in crate::storage::maintenance::legacy::association::preparation) fn scratch(
    memory: &CleanupMemory,
) -> Result<FixedControlScratch, LegacyIssue> {
    FixedControlScratch::new(memory.reserve(FixedControlScratch::required_bytes())?).map_err(fixed)
}

pub(in crate::storage::maintenance::legacy::association::preparation) fn open(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<(File, FileIdentity), LegacyIssue> {
    let file =
        open_fixed_control(path, FixedControlKind::Directory, false, scratch).map_err(fixed)?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::Directory).map_err(fixed)?;
    Ok((file, stamp.identity()))
}

pub(super) fn validate_repository(path: &Path) -> Result<(), LegacyIssue> {
    if !path.is_absolute()
        || path.to_str().is_none()
        || path.file_name().and_then(|n| n.to_str()).is_none()
    {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
