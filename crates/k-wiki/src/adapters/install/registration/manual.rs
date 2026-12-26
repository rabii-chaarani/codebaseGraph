use super::*;

// Wiki reports migration instructions for remote-only targets. This does
// not install a client, expose a listener or change graph registrations.
pub(super) fn register(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
    options: &McpClientInstallOptions,
) -> Result<serde_json::Value, String> {
    if target.locality != McpTargetLocality::Manual {
        return install_mcp_server(descriptor, options);
    }
    let entry = descriptor.stdio_entry(true, false);
    let cleanup = format!(
        "Remove the legacy {DEFAULT_SERVER_NAME} entry from the manual {} configuration.",
        target.client
    );
    Ok(json!({
        "action": if options.dry_run { "dry_run" } else { "reported" },
        "client": target.client, "scope": target.scope,
        "server_name": descriptor.name, "method": "manual_metadata",
        "path": null, "command": null, "descriptor": descriptor.as_json(),
        "entry": entry, "target_locality": "manual",
        "payload": {"kind": "copilot_studio_manual_metadata", "stdio": entry,
            "notes": ["No local configuration is written. This server supports local stdio only."]},
        "legacy_cleanup": {"action":"manual_required", "requested":options.legacy_server_names,
            "instructions":[cleanup]}
    }))
}
