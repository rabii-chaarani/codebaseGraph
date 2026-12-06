use super::{FixedControlError, Path};
use crate::storage::locks::FileIdentity;
use {
    crate::storage::maintenance::lifecycle::controls::validate_metadata_creators,
    crate::storage::maintenance::lifecycle::controls::workspace_metadata_seal,
    crate::storage::maintenance::lifecycle::controls::WorkspaceControl,
};
use {
    crate::storage::maintenance::lifecycle::controls::workspace::terminal::invalid,
    crate::storage::maintenance::lifecycle::controls::workspace::terminal::terminal_io,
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
