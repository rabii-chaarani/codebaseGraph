use super::super::{Entry, FixedControlError, FixedControlScratch, FrameFiles};
use super::WorkspaceBinding;
use crate::storage::locks::read_coordination_incarnation;
use {
    crate::storage::maintenance::lifecycle::controls::workspace::terminal::invalid,
    crate::storage::maintenance::lifecycle::controls::workspace::terminal::terminal_io,
};

pub(super) fn verify(
    scope: &WorkspaceBinding,
    files: &FrameFiles,
    scratch: &mut FixedControlScratch,
) -> Result<(), FixedControlError> {
    if files.identity(Entry::Owner) != Some(scope.owner)
        || files.identity(Entry::Writers) != Some(scope.writers)
        || files.identity(Entry::Publisher) != Some(scope.publication_binding)
    {
        return Err(invalid("scope_control_ids"));
    }
    for entry in [Entry::Owner, Entry::Writers] {
        let file = files.open(entry, scratch)?;
        if read_coordination_incarnation(&file).map_err(terminal_io)? != Some(scope.nonce) {
            return Err(invalid("scope_coordination"));
        }
    }
    Ok(())
}
