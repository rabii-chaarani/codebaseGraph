use super::*;
pub(super) fn state_dir(root: &Path, config: &Value) -> Result<PathBuf, String> {
    let default = root.join(".codebaseGraph");
    match config.get("state_dir") {
        None | Some(Value::Null) => Ok(default),
        Some(Value::String(path)) => crate::api::context::resolve_identity_path(
            Path::new(path),
            Some(&default.join("config.json")),
        ),
        _ => Err("Invalid state_dir".into()),
    }
}
