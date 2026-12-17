use super::*;
pub(super) fn path(client: &str, target: &ResolvedMcpTarget) -> Result<PathBuf, String> {
    if client == "claude"
        && target.path.as_ref().is_some_and(|path| {
            path.file_name().and_then(|name| name.to_str()) == Some("claude_desktop_config.json")
        })
    {
        return Err(
            "Claude Desktop does not accept the managed loopback HTTP registration; use --mcp-transport stdio explicitly or target Claude Code"
                .to_string(),
        );
    }
    target.path.clone().ok_or_else(|| {
        format!(
            "no file-backed MCP config target is available for {}",
            target.client
        )
    })
}
pub(super) fn render(
    path: &std::path::Path,
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    options: &McpClientInstallOptions,
) -> Result<crate::api::lifecycle::mcp::formats::model::RenderedNativeConfig, String> {
    let existing = read_optional_text(path)?;
    let adapter = adapter_id(&target.client, &target.scope);
    let rendered = render_client_http_config(
        adapter,
        existing.as_deref(),
        descriptor,
        endpoint,
        &options.legacy_server_names,
    )?;
    if !options.dry_run && rendered.action != "unchanged" {
        write_text_atomic(path, &rendered.text)?;
    }
    Ok(rendered)
}
