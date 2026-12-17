use super::*;
pub(in crate::api::lifecycle) fn active_generation_id(paths: &GraphStatePaths) -> Option<String> {
    let path = paths.state_dir.join("storage").join("active.json");
    let value = read_json_file(&path).ok()?;
    value
        .get("generation_id")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

pub(in crate::api::lifecycle) fn active_db_path(paths: &GraphStatePaths) -> PathBuf {
    match active_generation_id(paths) {
        Some(generation) => paths
            .state_dir
            .join("storage")
            .join("generations")
            .join(format!("gen-{generation}"))
            .join("graph.ldb"),
        None => paths.db_path.clone(),
    }
}

pub(in crate::api::lifecycle) fn active_manifest_path(paths: &GraphStatePaths) -> PathBuf {
    match active_generation_id(paths) {
        Some(generation) => paths
            .state_dir
            .join("storage")
            .join("generations")
            .join(format!("gen-{generation}"))
            .join("manifest.json"),
        None => paths.manifest_path.clone(),
    }
}
