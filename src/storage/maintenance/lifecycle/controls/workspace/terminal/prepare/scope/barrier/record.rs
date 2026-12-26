use super::{invalid, FixedControlError, Path};
use crate::storage::locks::{FileIdentity, FixedControlScratch};
use {
    crate::storage::maintenance::lifecycle::controls::terminal_invalid,
    crate::storage::maintenance::lifecycle::controls::WorkspaceParentRecord,
};

mod file;

pub(super) fn read(
    root: &Path,
    path: &Path,
    expected: FileIdentity,
    scratch: &mut FixedControlScratch,
) -> Result<WorkspaceParentRecord, FixedControlError> {
    let file = file::open(path, expected, scratch)?;
    let parent: WorkspaceParentRecord =
        serde_json::from_reader(file).map_err(|_| terminal_invalid())?;
    if !parent.root.is_absolute() || parent.root == root {
        return Err(invalid("parent_record_path"));
    }
    Ok(parent)
}
