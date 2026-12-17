use super::*;
pub(super) fn payload(
    target: &ResolvedMcpTarget,
    path: PathBuf,
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    dry_run: bool,
    rendered: crate::api::lifecycle::mcp::formats::model::RenderedNativeConfig,
) -> serde_json::Value {
    json!({
        "action": if dry_run { "dry_run" } else { rendered.action.as_str() },
        "client": target.client,
        "scope": target.scope,
        "server_name": descriptor.name,
        "method": "file_adapter",
        "path": path,
        "command": serde_json::Value::Null,
        "descriptor": endpoint_json(descriptor, endpoint),
        "entry": rendered.entry,
        "patch": rendered.patch,
        "payload": rendered.payload,
        "target_locality": target.locality.as_str(),
        "legacy_cleanup": rendered.legacy_cleanup,
        "restart_required": rendered.action == "updated",
        "restart_instructions": if rendered.action == "updated" {
            Some(format!("Restart {} so any existing host-owned stdio process is released.", target.client))
        } else {
            None
        },
    })
}
