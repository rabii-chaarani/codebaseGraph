use super::*;
pub(in crate::api::lifecycle::mcp::migration) fn load(
    request: &Migration,
) -> Result<(PathBuf, PathBuf, String, Value), String> {
    let root = crate::api::context::resolve_repository_root(request.root.as_deref())?;
    let path = root.join(".codebaseGraph/config.json");
    let before = read(&path)?;
    let payload: Value = serde_json::from_str(&before).map_err(error)?;
    Ok((root, path, before, payload))
}
