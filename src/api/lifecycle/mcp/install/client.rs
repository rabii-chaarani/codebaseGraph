use super::*;
pub(super) fn install_mcp_client_configuration(
    client: &str,
    scope: &str,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    let target = resolve_mcp_target(
        client,
        scope,
        descriptor,
        options.client_config_path.clone(),
    )?;
    let native_command = native_client_command(client, descriptor, &target.scope);
    if target.locality == McpTargetLocality::Manual {
        return Err(format!(
            "{client} requires a remote server and does not support local stdio"
        ));
    }
    check_existing(&target, descriptor, options)?;
    let command = native_command.as_deref();
    let (process, error) = discovery::prepare(client, &target, descriptor, options, command)?;
    if let (Some(process), Some(args)) = (process, command) {
        return run::native(process, args, &target, descriptor, options);
    }
    fallback::apply(&target, descriptor, options, command, error)
}

fn check_existing(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> Result<(), String> {
    if options.existing_entry_policy == McpExistingEntryPolicy::RejectDifferent
        && target.path.as_ref().is_some_and(|path| path.is_file())
    {
        file_adapter_result(
            target,
            descriptor,
            true,
            options.existing_entry_policy,
            &options.legacy_server_names,
        )?;
    }
    Ok(())
}
