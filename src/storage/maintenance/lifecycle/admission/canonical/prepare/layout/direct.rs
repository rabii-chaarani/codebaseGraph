use crate::storage::maintenance::lifecycle::admission::{
    invalid, AdmissionError, DirectLayout, Problem, ReferenceDomain,
};

use super::{Layout, WorkspacePaths};
use crate::storage::inventory::DirectPair;

pub(super) fn paths(pair: &DirectPair) -> Result<(ReferenceDomain, Layout), AdmissionError> {
    let direct = DirectLayout::new(&pair.database, &pair.manifest);
    let domain = ReferenceDomain::direct(&direct).map_err(|_| invalid(Problem::InvalidRecord));
    let layout = Layout {
        worker: direct.worker_lock_path(),
        state_lock: None,
        workspaces: WorkspacePaths {
            workers: direct.worker_workspace_root_path(),
            phases: direct.phase_workspace_root(),
            state: direct.worker_state_path(),
            direct: true,
        },
    };
    Ok((domain?, layout))
}
