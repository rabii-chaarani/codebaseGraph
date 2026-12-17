use super::*;

pub(super) fn failed(
    active: &mut Active,
    worker_pid: &mut impl FnMut(Option<u32>),
    error: String,
) -> String {
    // A failed control exchange is ambiguous: retain evidence unless a
    // subsequent authenticated teardown proves the containment empty.
    match active.child.terminate("supervision failed") {
        Ok(outcome) if outcome.containment_empty => {
            join_progress(active.progress.take());
            finish_empty_worker_workspace(active.job.owner.take(), &active.job.workspace);
            clear_worker_execution_state(
                &active.job.state_path,
                &active.descriptor.build_id,
                &active.job.workspace,
                worker_pid,
            );

            format!("failed to supervise materialization worker: {error}")
        }
        _ => {
            worker_pid(None);
            containment_unknown_error(error)
        }
    }
}
pub(super) fn join_progress(progress: Option<thread::JoinHandle<ProgressDrainStats>>) {
    if let Some(progress) = progress {
        let _ = progress.join();
    }
}

pub(super) fn clear_worker_execution_state(
    state_path: &Path,
    build_id: &str,
    workspace: &Path,
    worker_pid: &mut impl FnMut(Option<u32>),
) {
    worker_pid(None);
    remove_worker_state(state_path, build_id);
    cleanup_worker_workspace(workspace);
}
