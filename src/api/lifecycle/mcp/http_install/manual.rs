use super::*;
pub(super) fn payload(
    client: &str,
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> serde_json::Value {
    json!({
        "action": "manual_remote_required",
        "client": client,
        "scope": target.scope,
        "server_name": descriptor.name,
        "method": "manual_metadata",
        "path": serde_json::Value::Null,
        "command": serde_json::Value::Null,
    "descriptor":metadata(descriptor),
        "entry": serde_json::Value::Null,
        "payload": {
            "public_https_required": true,
            "loopback_registered": false,
            "tunnel_provisioned": false,
            "instructions": "Deploy codebase-graph behind a publicly reachable HTTPS endpoint and register that URL manually."
        },
        "target_locality": target.locality.as_str(),
        "legacy_cleanup": manual_legacy_cleanup_payload(client, &options.legacy_server_names),
    })
}
fn metadata(descriptor: &McpServerDescriptor) -> serde_json::Value {
    json!({
                    "name": descriptor.name,
                    "transport": "remote_https",
                    "repo_root": descriptor.repo_root,
                    "tool_policy": descriptor.tool_policy,
    })
}
