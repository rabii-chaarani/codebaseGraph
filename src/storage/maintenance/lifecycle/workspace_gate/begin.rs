use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::lifecycle::controls::with_terminal_workspace,
    crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace,
};

use super::errors::fixed_invalid;
use super::outcome::WorkspaceRemovalProgress;
use super::parent_controls;
use super::prepared::PreparedWorkspaceRemoval;

mod intent;

/// Emit the initial intent only from the actual terminal callback.
pub(crate) fn begin_workspace_root_removal(
    terminal: &mut PreparedTerminalWorkspace,
    prepared: &mut PreparedWorkspaceRemoval,
    grant: &mut MutationGrant,
) -> Result<WorkspaceRemovalProgress, FixedControlError> {
    if !prepared.initial
        || !prepared.usable
        || terminal.root() != prepared.paths.root
        || terminal.scope_digest() != prepared.spec.scope_digest
    {
        return Err(fixed_invalid());
    }
    // Fixed selector admission precedes the terminal scope's epoch advance.
    let controls = parent_controls::open(
        &prepared.paths.parent_root,
        prepared.transport.binding.root,
        &prepared.transport.source,
        &mut prepared.scratch,
        grant,
    )?;
    let effects = prepared
        .transport
        .remove_end
        .checked_mul(2)
        .ok_or_else(fixed_invalid)?;
    with_terminal_workspace(terminal, grant, effects, &mut |lease, grant| {
        intent::publish(prepared, &controls, lease, grant)
    })?;
    Ok(WorkspaceRemovalProgress::Pending)
}
