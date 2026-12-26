use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::super::super::record::RemovalState;
use super::super::result::PreparedRemoval;
use super::Assembly;

pub(in crate::storage::maintenance::lifecycle::workspace_gate::prepare) fn seal(
    mut assembly: Assembly<'_>,
    memory: &CleanupMemory,
) -> PreparedRemoval {
    let initial = assembly.intent.terminal.is_some();
    if initial {
        assembly
            .authority
            .transport
            .plan(RemovalState::Removing(assembly.intent.spec))?;
        assembly.authority.transport.remove_end = assembly.authority.transport.writes.count;
    } else {
        assembly.authority.transport.remove_end = assembly.authority.transport.recovery_end;
        assembly.authority.transport.plan(RemovalState::Idle)?;
    }

    assembly.build(memory)
}
