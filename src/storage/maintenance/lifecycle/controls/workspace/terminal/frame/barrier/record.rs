use super::super::super::invalid;
use super::FixedControlError;
use crate::storage::locks::{open_fixed_control, FixedControlKind, FixedControlScratch};
use crate::storage::maintenance::lifecycle::controls::terminal_invalid;
use std::path::{Path, PathBuf};

pub(super) fn path(
    root: &Path,
    record: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<PathBuf, FixedControlError> {
    let file = open_fixed_control(record, FixedControlKind::File, false, scratch)?;
    if file.metadata()?.len() > 131072 {
        return Err(invalid("barrier_size"));
    }
    let path: PathBuf = serde_json::from_reader(file).map_err(|_| terminal_invalid())?;
    if !path.is_absolute() || path == root {
        return Err(invalid("barrier_path"));
    }
    Ok(path)
}
