use super::{Entry, FixedControlError, FixedControlScratch, FrameFiles};
use crate::storage::maintenance::lifecycle::controls::workspace::terminal::invalid;
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceBinding,
    crate::storage::maintenance::lifecycle::controls::WorkspaceControl,
};

mod binding;
mod frames;

pub(super) fn read(
    binding_file: &File,
    scope: &WorkspaceBinding,
    files: &FrameFiles,
    scratch: &mut FixedControlScratch,
) -> Result<WorkspaceControl, FixedControlError> {
    binding::verify(binding_file, scope, files)?;
    let control = frames::read(scope.nonce, files, scratch)?;
    if !control.is_terminal_complete() {
        return Err(invalid("terminal_control"));
    }
    Ok(control)
}
