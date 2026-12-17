use super::*;
pub(super) fn file_adapter_result(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    dry_run: bool,
    existing_entry_policy: McpExistingEntryPolicy,
    legacy_server_names: &[String],
) -> Result<serde_json::Value, String> {
    let path = target.path.clone().ok_or_else(|| {
        format!(
            "no file-backed MCP config target is available for {}",
            target.client
        )
    })?;
    let existing = read_optional_text(&path)?;
    let adapter = adapter_id(&target.client, &target.scope);
    let rendered = render_client_config(
        adapter,
        existing.as_deref(),
        descriptor,
        existing_entry_policy,
        legacy_server_names,
    )?;
    if !dry_run && rendered.action != "unchanged" {
        write_text_atomic(&path, &rendered.text)?;
    }
    Ok(payload(target, descriptor, dry_run, &path, rendered))
}
fn payload(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    dry_run: bool,
    path: &std::path::Path,
    rendered: crate::api::lifecycle::mcp::formats::model::RenderedNativeConfig,
) -> serde_json::Value {
    let action = if dry_run {
        "dry_run".to_string()
    } else {
        rendered.action.clone()
    };
    json!({
        "action": action,
        "client": target.client,
        "scope": target.scope,
        "server_name": descriptor.name,
        "method": "file_adapter",
        "path": path.to_string_lossy(),
        "command": serde_json::Value::Null,
        "descriptor": descriptor.as_json(),
        "entry": rendered.entry,
        "patch": rendered.patch,
        "payload": rendered.payload,
        "target_locality": target.locality.as_str(),
        "legacy_cleanup": rendered.legacy_cleanup,
    })
}
