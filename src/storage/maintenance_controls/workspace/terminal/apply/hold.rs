use super::{FixedControlError, MutationGrant, PreparedTerminalWorkspace};
use crate::storage::locks::RootedDirectory;

mod frame;
mod gate;

pub(super) use frame::frame;
pub(super) use gate::startup_gate;

pub(super) fn directory(
    prepared: &mut PreparedTerminalWorkspace,
    grant: &mut MutationGrant,
) -> Result<RootedDirectory, FixedControlError> {
    grant.take_entry()?;
    RootedDirectory::open_fixed(
        &prepared.frame.root,
        prepared.frame.scope.root,
        true,
        &mut prepared.scratch,
    )
}
