use super::*;
pub(super) fn manual(
    client: &str,
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> serde_json::Value {
    let metadata = copilot_studio_metadata(descriptor);
    json!({
        "action": if options.dry_run { "dry_run" } else { "reported" },
        "client": client,
        "scope": target.scope,
        "server_name": descriptor.name,
        "method": "manual_metadata",
        "path": serde_json::Value::Null,
        "command": serde_json::Value::Null,
        "descriptor": descriptor.as_json(),
        "entry": metadata["stdio"].clone(),
        "payload": metadata,
        "target_locality": target.locality.as_str(),
        "legacy_cleanup": manual_legacy_cleanup_payload(client, &options.legacy_server_names),
    })
}
pub(super) fn native(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
    command: &[String],
    action: &str,
) -> serde_json::Value {
    json!({
        "action": action,
        "client": target.client,
        "scope": target.scope,
        "server_name": descriptor.name,
        "method": "native_cli",
        "path": serde_json::Value::Null,
        "command": command,
        "descriptor": descriptor.as_json(),
        "entry": descriptor.stdio_entry(false, false),
        "target_locality": target.locality.as_str(),
        "legacy_cleanup": {"action": "unchanged", "requested": &options.legacy_server_names},
    })
}
