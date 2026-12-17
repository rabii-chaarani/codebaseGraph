use super::*;
pub(super) fn attach(
    payload: &mut Value,
    paths: &GraphStatePaths,
    runtime: Option<&crate::api::context::RepoRuntime>,
) {
    payload["db_path"] = json!(runtime
        .map(|runtime| runtime.db_path.clone())
        .unwrap_or_else(|| active_db_path(paths)));
    payload["database_path"] = json!(runtime
        .map(|runtime| runtime.db_path.clone())
        .unwrap_or_else(|| active_db_path(paths)));
    payload["manifest_path"] = json!(runtime
        .map(|runtime| runtime.manifest_path.clone())
        .unwrap_or_else(|| active_manifest_path(paths)));
    payload["config_path"] = json!(paths.config_path);
}
