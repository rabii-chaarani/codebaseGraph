use std::path::Path;

use crate::storage::locks::{FileIdentity, FixedControlError};
use {
    crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace,
    crate::storage::maintenance::lifecycle::controls::WorkspaceRemovalScope,
};

use super::super::super::super::errors::fixed_invalid;

pub(super) fn binding(
    terminal: &PreparedTerminalWorkspace,
    root: &Path,
    parent: FileIdentity,
    reference: (FileIdentity, FileIdentity, [u8; 32], FileIdentity),
    startup: FileIdentity,
) -> Result<WorkspaceRemovalScope, FixedControlError> {
    let scope = terminal.removal_scope();
    if terminal.root() != root
        || scope.parent_reference != reference
        || scope.startup_gate != startup
        || scope.parent != parent
    {
        return Err(fixed_invalid());
    }

    Ok(scope)
}
