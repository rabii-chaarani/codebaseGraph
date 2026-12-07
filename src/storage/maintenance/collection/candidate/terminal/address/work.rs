use super::super::super::Work;
use super::{terminal_path_address, CursorAddress, MaintenanceTarget, ReferenceDomain};

pub(in crate::storage::maintenance::collection::candidate) fn terminal_work_address(
    work: &Work,
    domain: &ReferenceDomain,
    target: &MaintenanceTarget,
) -> Option<CursorAddress> {
    let root = match work {
        Work::Terminal(work) => work.ready.root(),
        Work::WorkspaceRoot { removal, .. } => removal.root(),
        _ => return None,
    };
    terminal_path_address(root, domain, target).map(|(_, address)| address)
}
