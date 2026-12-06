use super::super::{FixedControlError, FixedControlScratch, FrameFiles};
use super::{coordination, Path, WorkspaceBinding};
use crate::storage::maintenance_controls::terminal_invalid;
use crate::storage::maintenance_controls::workspace::terminal::{invalid, terminal_io};

pub(super) fn parent<'a>(
    root: &'a Path,
    scope: &WorkspaceBinding,
    files: &FrameFiles,
    scratch: &mut FixedControlScratch,
) -> Result<&'a Path, FixedControlError> {
    coordination::verify(scope, files, scratch)?;
    let parent = root.parent().ok_or_else(terminal_invalid)?;
    if crate::storage::locks::path_identity(parent).map_err(terminal_io)? != scope.registry {
        return Err(invalid("registry_parent"));
    }
    Ok(parent)
}
