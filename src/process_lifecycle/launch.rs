use super::*;
pub(super) fn spawn(spec: &SpawnSpec, dir: &Path) -> Result<GuardianChild, String> {
    let guardian_executable = match &spec.guardian_executable {
        Some(executable) => executable.clone(),
        None => std::env::current_exe().map_err(err)?,
    };
    let mut command = Command::new(guardian_executable);
    command
        .args(["__codebase_graph_internal", "build-guardian-v2"])
        .arg(dir.join("launch.json"))
        .stdin(Stdio::piped())
        .stdout(match spec.stdout {
            OutputMode::Pipe => Stdio::piped(),
            OutputMode::Null => Stdio::null(),
        })
        .stderr(Stdio::from(open_private_append(&spec.stderr_path)?));
    platform::configure_guardian(&mut command);
    Ok(GuardianChild(Some(command.spawn().map_err(err)?)))
}
