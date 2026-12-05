use crate::api::lifecycle::mcp::types::McpServerDescriptor;
use serde_json::json;

pub(in crate::api::lifecycle) fn manual_metadata_client(client: &str) -> bool {
    matches!(client, "copilot-studio" | "microsoft-copilot")
}

pub(super) fn manual_legacy_cleanup_payload(
    client: &str,
    legacy_server_names: &[String],
) -> serde_json::Value {
    let requested = legacy_server_names
        .iter()
        .filter(|name| !name.trim().is_empty())
        .cloned()
        .collect::<Vec<_>>();
    json!({
        "action": if requested.is_empty() { "unchanged" } else { "manual_required" },
        "requested": requested,
        "instructions": if requested.is_empty() {
            Vec::<String>::new()
        } else {
            vec![format!(
                "Remove legacy MCP server entries {:?} from the manual {} configuration.",
                requested, client
            )]
        },
    })
}

pub(super) fn copilot_studio_metadata(descriptor: &McpServerDescriptor) -> serde_json::Value {
    let mut metadata = json!({
        "kind": "copilot_studio_manual_metadata",
        "stdio": descriptor.stdio_entry(true, false),
        "notes": [
            "No local client configuration file is written for Copilot Studio.",
            "Remote Copilot Studio use requires user-managed endpoint exposure, bearer-token configuration, and TLS.",
        ],
    });
    if let Some(http) = &descriptor.manual_http_metadata {
        metadata["http"] = http.clone();
    }
    metadata
}
