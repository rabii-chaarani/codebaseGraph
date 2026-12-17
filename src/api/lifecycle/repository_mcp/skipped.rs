use super::*;
pub(super) fn payload(
    options: &LifecycleOptions,
    descriptor: &McpServerDescriptor,
    daemon: Option<serde_json::Value>,
) -> serde_json::Value {
    attach_daemon_payload(
        json!({
            "action": "skipped",
            "client": options.mcp_client,
            "scope": "local",
            "server_name": descriptor.name,
            "method": serde_json::Value::Null,
            "path": serde_json::Value::Null,
            "command": serde_json::Value::Null,
            "descriptor": descriptor.as_json(),
            "entry": descriptor.stdio_entry(false, true),
        }),
        daemon,
    )
}
