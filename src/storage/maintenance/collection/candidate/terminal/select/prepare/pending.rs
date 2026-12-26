use super::super::super::super::{
    admission, CleanupMemory, MaintenanceTarget, MemoryBox, ReferenceDomain,
};
use super::super::super::address::terminal_path_address;
use super::{CandidateError, Search, Work};

pub(in crate::storage::maintenance::collection::candidate::terminal::select) fn pending(
    search: &Search<'_>,
) -> Result<Option<Work>, CandidateError> {
    if let Some(removal) =
        boxed_pending_workspace_removal(search.target, search.domain, search.memory)?
    {
        if terminal_path_address(removal.root(), search.domain, search.target)
            .is_some_and(|(category, _)| category == search.category)
        {
            return Ok(Some(Work::WorkspaceRoot {
                terminal: None,
                removal,
            }));
        }
    }
    Ok(None)
}

#[inline(never)]
fn boxed_pending_workspace_removal(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<
    Option<
        MemoryBox<crate::storage::maintenance::lifecycle::workspace_gate::PreparedWorkspaceRemoval>,
    >,
    CandidateError,
> {
    crate::storage::maintenance::lifecycle::workspace_gate::prepare_pending_workspace_root_removal_for_target(
        target, domain, memory,
    )
    .map_err(admission)
}
#[inline(never)]
pub(super) fn boxed_workspace_removal(
    path: &std::path::Path,
    domain: &ReferenceDomain,
    terminal: &crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace,
    memory: &CleanupMemory,
) -> Result<
    MemoryBox<crate::storage::maintenance::lifecycle::workspace_gate::PreparedWorkspaceRemoval>,
    CandidateError,
> {
    crate::storage::maintenance::lifecycle::workspace_gate::prepare_workspace_root_removal_boxed(
        path,
        domain,
        Some(terminal),
        memory,
    )
    .map_err(|error| {
        #[cfg(test)]
        if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
            eprintln!("workspace preparation failed: {error:?}");
        }
        admission(error)
    })
}
