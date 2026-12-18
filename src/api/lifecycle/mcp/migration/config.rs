use super::super::descriptor::build_mcp_descriptor;
use super::super::types::McpServerDescriptor;
use super::*;
use serde_json::json;
pub(super) fn read(path: &Path) -> Result<String, String> {
    let metadata = fs::symlink_metadata(path).map_err(error)?;
    if !metadata.is_file() || path.parent().is_some_and(Path::is_symlink) {
        return Err(format!(
            "Expected a regular configuration file at {}",
            path.display()
        ));
    }
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}
pub(super) fn descriptor(root: &Path, path: &Path) -> Result<McpServerDescriptor, String> {
    let mut d = build_mcp_descriptor(None, Some(path.to_owned()), Some(root.to_owned()))?;
    d.repo_root = root.to_path_buf();
    d.command = std::env::current_exe()
        .map_err(error)?
        .into_os_string()
        .into_string()
        .map_err(|_| "Non-UTF8 executable path")?;
    d.args = vec![
        "mcp".into(),
        "start".into(),
        "--config".into(),
        path.to_str().ok_or("Non-UTF8 config path")?.into(),
    ];
    Ok(d)
}
pub(super) fn render(payload: &mut Value, d: &McpServerDescriptor) -> Result<String, String> {
    let settings = payload["mcp"]
        .as_object_mut()
        .ok_or("Invalid MCP settings")?;
    settings.remove("http");
    let command = std::iter::once(&d.command)
        .chain(&d.args)
        .collect::<Vec<_>>();
    settings.insert("command".into(), json!(command));
    serde_json::to_string_pretty(payload)
        .map(|s| s + "\n")
        .map_err(error)
}

mod source;
pub(super) use source::load;
