use super::*;
pub(super) fn command(
    spec: &SpawnSpec,
    d: &BuildDescriptorV2,
    writer: &File,
    watch_fd: i32,
) -> Result<Command, String> {
    let spec_path = d.lifecycle_dir.join("exec.json");
    write_json(
        &spec_path,
        &Launch {
            spec: spec.clone(),
            descriptor: d.clone(),
            workspace_startup: None,
        },
    )?;
    let mut command = Command::new(std::env::current_exe().map_err(err)?);
    command
        .args(["__codebase_graph_internal", "contained-exec-v2"])
        .arg(&spec_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    command
        .env(FD_ENV, writer.as_raw_fd().to_string())
        .env(PROOF_ENV, &spec_path)
        .env(WATCH_ENV, watch_fd.to_string());
    let fd = writer.as_raw_fd();
    prepare(&mut command, fd, watch_fd);
    Ok(command)
}
fn prepare(command: &mut Command, fd: i32, watch_fd: i32) {
    unsafe {
        command.pre_exec(move || {
            if libc::setpgid(0, 0) < 0 {
                return Err(io::Error::last_os_error());
            }
            if libc::fcntl(fd, libc::F_SETFD, 0) < 0 || libc::fcntl(watch_fd, libc::F_SETFD, 0) < 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}
