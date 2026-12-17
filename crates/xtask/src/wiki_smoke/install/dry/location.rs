use super::*;
pub(super) fn validate_path(
    payload: &Value,
    repo_root: &Path,
) -> Result<std::path::PathBuf, String> {
    let expected_path = repo_root
        .canonicalize()
        .map_err(|error| format!("failed to canonicalize repo root for dry-run smoke: {error}"))?
        .join(".codex/config.toml");
    let reported_path = payload
        .get("path")
        .and_then(Value::as_str)
        .ok_or("dry-run MCP install did not report path")?;
    if Path::new(reported_path) != expected_path {
        return Err(format!(
            "dry-run MCP install expected path {}, got {}",
            expected_path.display(),
            reported_path
        ));
    }
    if payload
        .pointer("/verification/reason")
        .and_then(Value::as_str)
        != Some("dry_run")
    {
        return Err("dry-run MCP install did not report verification as skipped".to_string());
    }
    Ok(expected_path)
}
