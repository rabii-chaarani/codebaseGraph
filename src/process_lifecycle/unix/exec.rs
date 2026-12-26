use super::*;
pub(in crate::process_lifecycle) fn run_exec(path: &Path) -> Result<(), String> {
    let launch: Launch = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    if inherited_proof()?.is_none() {
        return Err("contained exec has no inherited writer".into());
    }
    if unsafe { libc::getpgrp() } != unsafe { libc::getpid() } {
        return Err("contained exec is not its anchored group leader".into());
    }
    write_json(
        &launch.descriptor.lifecycle_dir.join("inherited.ack"),
        &true,
    )?;
    let mut gate = [0];
    std::io::stdin().read_exact(&mut gate).map_err(err)?;
    if gate != *b"S" {
        return Err("invalid contained START gate".into());
    }
    std::env::set_var(GROUP_ENV, unsafe { libc::getpgrp() }.to_string());
    let mut command = Command::new(&launch.spec.program);
    command.args(&launch.spec.args).stdin(Stdio::null());
    configure_inherited_command(&mut command)?;
    Err(err(command.exec()))
}
