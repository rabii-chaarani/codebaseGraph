use super::*;

pub(super) fn run(
    request: &LadybugWritePhaseRequest,
    command: Command,
    request_path: &Path,
    stderr_path: &Path,
) -> Result<u64, NativeError> {
    let mut child = spawn(command, request_path, stderr_path)?;
    let (status, high_water_bytes) = super::monitor::wait(&mut child, request_path)?;
    if !status.success() {
        let stderr = read_error_tail(stderr_path).unwrap_or_default();
        return Err(NativeError::Database(isolated_phase_error(
            request,
            &status.to_string(),
            &stderr,
        )));
    }
    cleanup_phase_files(request_path, stderr_path);
    Ok(high_water_bytes)
}
fn spawn(
    mut command: Command,
    request_path: &Path,
    stderr_path: &Path,
) -> Result<std::process::Child, NativeError> {
    // Preserve the root guardian's proof writer through both the native child
    // and the optional /usr/bin/time wrapper.
    process_lifecycle::configure_inherited_command(&mut command).map_err(NativeError::Database)?;
    let stderr = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(stderr_path)?;
    command.stdout(Stdio::null()).stderr(Stdio::from(stderr));
    let child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            cleanup_phase_files(request_path, stderr_path);
            return Err(NativeError::Database(format!(
                "failed to start Ladybug write phase: {error}"
            )));
        }
    };

    Ok(child)
}
