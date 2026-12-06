use super::super::FixedControlError;
use super::{File, Path, RootedDirectory, WorkspaceBinding};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::controls::workspace::terminal::invalid;
use {
    crate::storage::maintenance::lifecycle::controls::read_exact_image,
    crate::storage::maintenance::lifecycle::controls::terminal_invalid,
};

pub(super) fn open(
    root: &Path,
    file: &File,
    parent_stamp: Option<FileIdentity>,
) -> Result<(WorkspaceBinding, RootedDirectory), FixedControlError> {
    let scope = WorkspaceBinding::decode(&read_exact_image::<512>(file)?)
        .map_err(|_| terminal_invalid())?;
    let directory = RootedDirectory::open_readonly_root(root, scope.root)?;
    if scope.parent_record != parent_stamp {
        return Err(invalid("parent_record"));
    }
    Ok((scope, directory))
}
