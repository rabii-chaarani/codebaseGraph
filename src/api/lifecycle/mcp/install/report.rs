use super::*;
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
