use super::*;
pub(super) fn install(
    scope: &str,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> serde_json::Value {
    let results = supported_mcp_clients()
        .iter()
        .copied()
        .map(|client| {
            if super::super::metadata::manual_metadata_client(client) {
                return json!({"client":client,"action":"skipped","reason":"Remote-only client does not support stdio"});
            }
            install_mcp_client_configuration(client, scope, descriptor, options)
                .unwrap_or_else(|error| failure(client, scope, descriptor, error))
        })
        .collect::<Vec<_>>();
    json!({"results":results})
}
pub(super) fn failure(
    client: &str,
    scope: &str,
    descriptor: &McpServerDescriptor,
    error: String,
) -> serde_json::Value {
    json!({
        "action": "failed",
        "client": client,
        "scope": install_scope(client, scope),
        "server_name": &descriptor.name,
        "method": serde_json::Value::Null,
        "path": serde_json::Value::Null,
        "command": serde_json::Value::Null,
        "descriptor": descriptor.as_json(),
        "entry": {},
        "target_locality": serde_json::Value::Null,
        "legacy_cleanup": {"action": "not_run"},
        "error": error,
    })
}
