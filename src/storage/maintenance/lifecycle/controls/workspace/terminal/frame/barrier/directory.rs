use super::{File, FileIdentity, FixedControlError};
use crate::storage::locks::{
    open_fixed_control, FixedControlKind, FixedControlScratch, FixedFileStamp,
};
use std::path::Path;

pub(super) fn open(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<File, FixedControlError> {
    open_fixed_control(path, FixedControlKind::Directory, false, scratch)
}

pub(super) fn identity(pin: &File) -> Result<FileIdentity, FixedControlError> {
    Ok(FixedFileStamp::capture(pin, FixedControlKind::Directory)?.identity())
}
