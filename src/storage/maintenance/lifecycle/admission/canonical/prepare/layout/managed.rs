use crate::storage::maintenance::lifecycle::admission::{
    invalid, AdmissionError, ManagedLayout, Path, Problem, ReferenceDomain,
};

use super::{Layout, WorkspacePaths};

pub(super) fn paths(storage: &Path) -> Result<(ReferenceDomain, Layout), AdmissionError> {
    let managed = ManagedLayout::new(storage);
    let domain = ReferenceDomain::managed(&managed).map_err(|_| invalid(Problem::InvalidRecord));
    let layout = Layout {
        worker: managed.worker_lock_path(),
        state_lock: Some(managed.state_lock_path()),
        workspaces: WorkspacePaths {
            workers: storage.join("workers"),
            phases: managed.phase_workspace_root(),
            state: managed.worker_state_path(),
            direct: false,
        },
    };
    Ok((domain?, layout))
}
