use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::errors::fixed_invalid;
use super::super::outcome::{WorkspaceRemovalProgress, WorkspaceRootOutcome};
use super::super::prepared::PreparedWorkspaceRemoval;
use super::{admission, continuation};

/// Advance a durable exact Removing intent, touching only the fixed metadata
/// names while the parent controls and actual startup gate are held.
pub(crate) fn advance_workspace_root_removal(
    prepared: &mut PreparedWorkspaceRemoval,
    grant: &mut MutationGrant,
    done_entries: usize,
    done: &mut impl FnMut(
        &WorkspaceRootOutcome<'_>,
        &mut MutationGrant,
    ) -> Result<(), FixedControlError>,
) -> Result<WorkspaceRemovalProgress, FixedControlError> {
    if prepared.initial || !prepared.usable || done_entries > 16 {
        return Err(fixed_invalid());
    }
    // A still-present root requires a smaller batch for its longer admission.
    let effect_entries = if prepared.root_was_present { 16 } else { 32 };
    let mut admission = admission::acquire(prepared, grant)?;
    continuation::run(
        prepared,
        &mut admission,
        grant,
        effect_entries,
        done_entries,
        done,
    )
}
