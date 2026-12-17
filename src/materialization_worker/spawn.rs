use super::*;
pub(super) fn prepare(job: &mut Job, executable: &Path) -> Result<PreparedChild, String> {
    let spec = specification(&job.workspace, executable);
    match PreparedChild::prepare(spec) {
        Ok(child) => Ok(child),
        Err(error) => {
            // A failed READY may still have a guardian or contained descendants.
            if process_lifecycle::cleanup_if_inactive(&job.workspace).unwrap_or(false) {
                finish_empty_worker_workspace(job.owner.take(), &job.workspace);
                return Err(error);
            }
            Err(containment_unknown_error(error))
        }
    }
}
pub(super) fn specification(workspace: &Path, executable: &Path) -> SpawnSpec {
    let request_path = workspace.join("request.json");
    let result_path = workspace.join("result.json");
    let stderr_path = workspace.join("stderr.log");
    SpawnSpec {
        program: executable.to_path_buf(),
        guardian_executable: Some(executable.to_path_buf()),
        args: vec![
            "__codebase_graph_internal".into(),
            "materialization-worker-v2".into(),
            request_path.into_os_string(),
            result_path.into_os_string(),
        ],
        workspace: workspace.to_path_buf(),
        stderr_path,
        stdout: OutputMode::Pipe,
        parent_rss_pid: None,
    }
}
