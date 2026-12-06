use super::{invalid, FileIdentity, FixedControlError, FixedControlScratch, Path};
use crate::storage::locks::{file_identity, open_fixed_control, FixedControlKind};
use crate::storage::maintenance_controls::terminal_io;
use std::fs::File;

pub(super) fn open(
    path: &Path,
    expected: FileIdentity,
    scratch: &mut FixedControlScratch,
) -> Result<File, FixedControlError> {
    let file = open_fixed_control(path, FixedControlKind::File, false, scratch)?;
    if file_identity(&file).map_err(terminal_io)? != expected || file.metadata()?.len() > 131072 {
        return Err(invalid("parent_record_file"));
    }
    Ok(file)
}
