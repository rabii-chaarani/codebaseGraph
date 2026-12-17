use super::*;

pub(super) fn run(
    request: &LadybugWritePhaseRequest,
    executable: &Path,
    inherited: bool,
    registry_root: Option<PathBuf>,
) -> Result<u64, NativeError> {
    let (request_path, phase_owner) = write_phase_request_owned(request, registry_root.as_deref())?;
    let command = command(executable, request, &request_path)?;
    let stderr_path = request_path.with_extension("stderr");

    if phase_owner.is_some() {
        stderr::record(&stderr_path);
    }
    if inherited {
        return inherited::run(request, command, &request_path, &stderr_path);
    }
    let workspace = workspace_path(&request_path, registry_root.is_some());
    let result = run_guarded_phase(
        request,
        executable,
        command,
        &request_path,
        &stderr_path,
        workspace,
    );
    if let Some(owner) = phase_owner {
        owner.finish_if_empty();
    }
    result
}
pub(super) fn workspace_path(request_path: &Path, registered: bool) -> PathBuf {
    if registered {
        request_path
            .parent()
            .expect("phase request has a parent")
            .to_path_buf()
    } else {
        // Lower-level pipeline callers without storage ownership retain
        // their local fallback; API callers always supply a stable root.
        request_path.with_extension("containment")
    }
}
fn command(
    executable: &Path,
    request: &LadybugWritePhaseRequest,
    request_path: &Path,
) -> Result<Command, NativeError> {
    let mut command = traced_phase_command(executable, request, request_path)?;
    command
        .arg("__codebase_graph_internal")
        .arg("ladybug-write-phase-v2")
        .arg(request_path);
    Ok(command)
}
