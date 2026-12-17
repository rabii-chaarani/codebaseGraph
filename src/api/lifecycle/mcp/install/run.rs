use super::*;
pub(super) fn native(
    mut process: std::process::Command,
    command: &[String],
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    if options.dry_run {
        return Ok(report::native(
            target, descriptor, options, command, "dry_run",
        ));
    }
    let completed = process
        .output()
        .map_err(|error| format!("failed to run native client installer: {error}"))?;
    if completed.status.success() {
        return Ok(report::native(
            target, descriptor, options, command, "updated",
        ));
    }
    fallback::apply(
        target,
        descriptor,
        options,
        Some(command),
        Some(subprocess_error(&completed)),
    )
}
