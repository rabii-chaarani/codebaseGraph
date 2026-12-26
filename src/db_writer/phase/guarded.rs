use super::*;
pub(super) fn run_guarded_phase(
    request: &LadybugWritePhaseRequest,
    executable: &Path,
    command: Command,
    request_path: &Path,
    stderr_path: &Path,
    workspace: PathBuf,
) -> Result<u64, NativeError> {
    let spec = SpawnSpec {
        guardian_executable: Some(executable.to_path_buf()),
        program: PathBuf::from(command.get_program()),
        args: command.get_args().map(|arg| arg.to_os_string()).collect(),
        workspace: workspace.clone(),
        stderr_path: stderr_path.to_path_buf(),
        stdout: OutputMode::Null,
        parent_rss_pid: Some(std::process::id()),
    };
    let mut child = PreparedChild::prepare(spec).map_err(NativeError::Database)?;

    let paths = Paths {
        request: request_path,
        stderr: stderr_path,
        workspace: &workspace,
    };
    let outcome = supervise(&mut child, &paths)?;
    outcome::finish(request, outcome, &paths)
}
fn supervise(
    child: &mut PreparedChild,
    paths: &Paths<'_>,
) -> Result<process_lifecycle::ExitOutcome, NativeError> {
    child
        .start()
        .map_err(|error| paths.failure(child, "phase-start-failed", "start", error))?;
    child
        .wait()
        .map_err(|error| paths.failure(child, "phase-supervision-failed", "supervise", error))
}
