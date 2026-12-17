use super::*;
pub fn rename_mcp_server(
    source_name: &str,
    destination_name: &str,
    options: &McpClientRenameOptions,
) -> Result<serde_json::Value, String> {
    let target = &options.target;
    validate::names(target, source_name, destination_name)?;
    let path = file(target)?;
    let existing = read_optional_text(path)?.unwrap_or_default();
    let renamed = rename_client_registration(
        adapter_id(&target.client, &target.scope),
        &existing,
        source_name,
        destination_name,
    )?;
    if renamed.action != "unchanged" && !options.dry_run {
        write_text_atomic(path, &renamed.text)?;
    }
    Ok(json!({
        "action": if options.dry_run && renamed.action != "unchanged" { "dry_run" } else { renamed.action.as_str() },
        "planned_action": renamed.action,
        "client": target.client,
        "scope": target.scope,
        "path": path.to_string_lossy(),
        "target_locality": target.locality.as_str(),
        "source_name": source_name,
        "destination_name": destination_name,
        "registration": renamed.registration.map(|entry| json!({"command": entry.command, "args": entry.args})),
    }))
}
