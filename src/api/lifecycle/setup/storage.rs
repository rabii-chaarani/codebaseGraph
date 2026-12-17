use super::*;
pub(super) fn attach(
    payload: &mut Value,
    paths: &GraphStatePaths,
    runtime: Option<&crate::api::context::RepoRuntime>,
) {
    payload["storage_root"] = json!(runtime
        .and_then(|runtime| runtime.storage_root.clone())
        .unwrap_or_else(|| paths.state_dir.join("storage")));
    payload["storage_format"] = json!(runtime
        .map(|runtime| runtime.storage_format())
        .unwrap_or("managed_v2"));
    payload["writable"] = json!(runtime.map(|runtime| runtime.writable).unwrap_or(true));
    payload["active_generation"] = json!(runtime
        .and_then(|runtime| runtime.active_generation.clone())
        .or_else(|| active_generation_id(paths)));
    payload["pending_runs"] = json!(runtime.map(|runtime| runtime.pending_runs).unwrap_or(0));
    payload["cleanup_pending"] = json!(runtime
        .map(|runtime| runtime.cleanup_pending)
        .unwrap_or(false));
}
