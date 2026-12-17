use super::*;
pub(super) fn verify(stdout: Vec<u8>) -> Result<String, String> {
    let installed_stdout = String::from_utf8(stdout).map_err(|error| error.to_string())?;
    let installed: Value = serde_json::from_str(installed_stdout.trim()).map_err(|error| {
        format!("MCP install did not return valid JSON: {error}; stdout: {installed_stdout}")
    })?;
    if !matches!(
        installed.get("action").and_then(Value::as_str),
        Some("created" | "updated")
    ) || installed
        .pointer("/verification/ok")
        .and_then(Value::as_bool)
        != Some(true)
        || installed
            .pointer("/legacy_cleanup/action")
            .and_then(Value::as_str)
            != Some("renamed")
    {
        return Err(format!(
            "packaged MCP install did not update, verify, and preserve the legacy entry: {installed}"
        ));
    }
    let preserved_as = installed
        .pointer("/legacy_cleanup/preserved_as")
        .and_then(Value::as_str)
        .ok_or("packaged MCP install did not report the preserved legacy name")?;
    if !preserved_as.starts_with("k_wiki_structuralfactory_") {
        return Err(format!("unexpected preserved legacy name: {preserved_as}"));
    }
    Ok(preserved_as.to_owned())
}
