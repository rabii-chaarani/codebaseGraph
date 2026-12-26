use super::*;
pub(super) fn collect_name(result: &serde_json::Value, instruction_names: &mut BTreeSet<String>) {
    if let Some(name) = result
        .get("server_name")
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.trim().is_empty())
    {
        instruction_names.insert(name.to_string());
    }
}
pub(super) fn failed(
    request: &McpInstallRequest,
    client: &str,
    error: String,
) -> serde_json::Value {
    json!({
        "action": "failed",
        "client": client,
        "scope": &request.scope,
        "server_name": &request.name,
        "method": "file_adapter",
        "path": serde_json::Value::Null,
        "target_locality": serde_json::Value::Null,
        "legacy_cleanup": {"action": "not_run"},
        "error": error,
    })
}
pub(super) fn finish(
    all: bool,
    results: Vec<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    if all {
        Ok(json!({ "results": results }))
    } else {
        results
            .into_iter()
            .next()
            .ok_or_else(|| "no MCP install result was produced".to_string())
    }
}
pub(super) fn instructions(
    repository_root: &Path,
    request: &McpInstallRequest,
    instruction_names: BTreeSet<String>,
) -> Result<(), String> {
    if !request.dry_run && !instruction_names.is_empty() {
        install_instruction_blocks_with_servers(
            repository_root,
            &instruction_names.into_iter().collect::<Vec<_>>(),
        )?;
    }
    Ok(())
}
