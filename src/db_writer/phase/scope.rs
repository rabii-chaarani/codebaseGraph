use super::*;
impl Drop for PhaseWorkspaceScope {
    fn drop(&mut self) {
        PHASE_WORKSPACE_ROOT.with(|slot| *slot.borrow_mut() = self.0.take());
    }
}

pub(crate) fn with_phase_workspace_root<T>(root: PathBuf, execute: impl FnOnce() -> T) -> T {
    let previous = PHASE_WORKSPACE_ROOT.with(|slot| slot.replace(Some(root)));
    let _scope = PhaseWorkspaceScope(previous);
    execute()
}

pub(crate) fn phase_parent_run() -> Option<crate::storage::run_workspace::ParentRunScope> {
    PHASE_PARENT_RUN.with(|slot| slot.borrow().as_ref().map(|run| run.retain()))
}

pub(crate) fn phase_has_parent_workspace() -> bool {
    PHASE_PARENT_RUN.with(|slot| slot.borrow().is_some())
}

impl Drop for PhaseParentScope {
    fn drop(&mut self) {
        PHASE_PARENT_RUN.with(|slot| *slot.borrow_mut() = self.0.take());
    }
}
pub(crate) fn with_phase_workspace_scope<T>(
    root: PathBuf,
    parent: Option<crate::storage::run_workspace::ParentRunScope>,
    candidate: Option<std::sync::Arc<crate::storage::direct::CandidateReservation>>,
    execute: impl FnOnce() -> T,
) -> T {
    let previous = PHASE_PARENT_RUN.with(|slot| slot.replace(parent));
    let _parent = PhaseParentScope(previous);
    reservation::scoped(candidate, || with_phase_workspace_root(root, execute))
}
