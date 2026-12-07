use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::controls::TerminalWorkspaceLease;

use super::super::errors::fixed_invalid;
use super::super::parent_controls::ParentControls;
use super::super::prepared::PreparedWorkspaceRemoval;

pub(super) fn publish(
    prepared: &mut PreparedWorkspaceRemoval,
    controls: &ParentControls,
    lease: &TerminalWorkspaceLease<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let spec = &prepared.spec;
    let scope = lease.removal_scope();
    if (
        scope.root,
        scope.nonce,
        lease.source_epoch(),
        lease.admission_epoch(),
    ) != (
        spec.root,
        spec.nonce,
        spec.source_epoch,
        spec.admission_epoch,
    ) {
        return Err(fixed_invalid());
    }
    prepared.usable = false;
    let remove_end = prepared.transport.remove_end;
    controls.replay(&mut prepared.transport, 0..remove_end, grant)
}
