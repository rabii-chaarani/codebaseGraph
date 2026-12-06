use super::{FixedControlError, Path};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance_controls::workspace::terminal::{invalid, terminal_io};
use crate::storage::maintenance_controls::{
    validate_metadata_creators, workspace_metadata_seal, WorkspaceControl,
};

pub(super) fn verify(
    root: &Path,
    identity: FileIdentity,
    control: &WorkspaceControl,
) -> Result<(), FixedControlError> {
    validate_metadata_creators(root, identity, &control.metadata_creators).map_err(terminal_io)?;
    if workspace_metadata_seal(root, identity).map_err(terminal_io)? != control.metadata_seal {
        return Err(invalid("metadata_seal"));
    }
    Ok(())
}
