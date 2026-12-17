use super::*;
pub(super) fn prepare(
    client: &str,
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
    command: Option<&[String]>,
) -> Result<(Option<std::process::Command>, Option<String>), String> {
    let Some(command) = command.filter(|_| policy::eligible(options, target.locality)) else {
        return Ok((None, None));
    };
    let Some(program) = command.first() else {
        return Ok((None, None));
    };
    let Some(executable) = crate::client_process::discover(program)? else {
        return Ok((None, Some(format!("{program} executable not found"))));
    };
    let Some(path) = target.path.as_ref() else {
        return Ok((None, None));
    };
    // Construct and validate the invocation before reporting a dry run or
    // falling back to a file write. Encoding failures must not select a
    // different installation path.
    let mut process = executable.command(&command[1..])?;
    if crate::client_config::configure_command(&mut process, client, path)? {
        configure(&mut process, descriptor);
        return Ok((Some(process), None));
    }
    Ok((None, None))
}
fn configure(_process: &mut std::process::Command, _descriptor: &McpServerDescriptor) {
    #[cfg(windows)]
    if _process.get_current_dir().is_none() {
        _process.current_dir(&_descriptor.repo_root);
    }
}
