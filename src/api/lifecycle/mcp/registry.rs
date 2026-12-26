mod action;
use crate::api::lifecycle::files::{read_optional_text, write_text_atomic};
use crate::api::lifecycle::mcp::formats::{
    inspect_client_endpoint_registration, remove_client_config, rename_client_registration,
};
use crate::api::lifecycle::mcp::metadata::manual_legacy_cleanup_payload;
use crate::api::lifecycle::mcp::target::adapter_id;
use crate::api::lifecycle::mcp::types::{
    McpClientRemovalOptions, McpClientRenameOptions, McpServerRegistration, McpTargetLocality,
    ResolvedMcpTarget,
};
use serde_json::json;

mod remove;
mod rename;
mod validate;
pub use remove::remove_mcp_server;
pub use rename::rename_mcp_server;
fn file(target: &ResolvedMcpTarget) -> Result<&std::path::Path, String> {
    target.path.as_deref().ok_or_else(|| {
        format!(
            "no file-backed MCP config target is available for {}",
            target.client
        )
    })
}
pub fn inspect_mcp_server(
    server_name: &str,
    target: &ResolvedMcpTarget,
) -> Result<Option<McpServerRegistration>, String> {
    if target.locality == McpTargetLocality::Manual {
        return Ok(None);
    }
    let path = file(target)?;
    let Some(existing) = read_optional_text(path)? else {
        return Ok(None);
    };
    inspect_client_endpoint_registration(
        adapter_id(&target.client, &target.scope),
        &existing,
        server_name,
    )
}

#[cfg(test)]
#[test]
fn only_planned_removal_is_dry_run() {
    assert_eq!(action::reported("unchanged", true), "unchanged");
    assert_eq!(action::reported("removed", true), "dry_run");
    assert_eq!(action::reported("removed", false), "removed");
}
