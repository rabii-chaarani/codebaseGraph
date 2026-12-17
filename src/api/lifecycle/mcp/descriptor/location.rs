use super::*;
pub(super) fn root(
    setup_config: Option<&serde_json::Value>,
    config_path: &Path,
    resolved_repo_root: PathBuf,
) -> PathBuf {
    setup_config
        .and_then(|payload| payload.get("repo_root"))
        .and_then(serde_json::Value::as_str)
        .map(expand_path)
        .unwrap_or_else(|| {
            config_path
                .parent()
                .and_then(Path::parent)
                .map(Path::to_path_buf)
                .unwrap_or(resolved_repo_root)
        })
}
pub(super) fn name(setup_config: Option<&serde_json::Value>, repo_root: &Path) -> String {
    setup_config
        .and_then(|payload| payload.get("repo_name"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| {
            safe_name(
                repo_root
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("repository"),
            )
        })
}
