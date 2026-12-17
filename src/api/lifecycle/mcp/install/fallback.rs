use super::*;
pub(super) fn apply(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
    native_command: Option<&[String]>,
    native_error: Option<String>,
) -> Result<serde_json::Value, String> {
    let mut payload = file_adapter_result(
        target,
        descriptor,
        options.dry_run,
        options.existing_entry_policy,
        &options.legacy_server_names,
    )?;
    if let Some(command) = native_command {
        payload["native_command"] = json!(command);
    }
    if let Some(error) = native_error {
        payload["native_error"] = json!(error);
    }
    Ok(payload)
}
