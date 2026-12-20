use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn write_legacy_install_config(root: &Path) {
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&state).unwrap();
    fs::write(
        state.join("config.json"),
        serde_json::to_string_pretty(&json!({
            "schema_version": 1,
            "repo_root": root,
            "database_path": state.join("legacy.ldb"),
            "manifest_path": state.join("legacy-manifest.json"),
        }))
        .unwrap(),
    )
    .unwrap();
}

pub(crate) fn write_legacy_root(root: &Path) -> PathBuf {
    let state_dir = root.join(".codebaseGraph");
    fs::create_dir_all(&state_dir).unwrap();
    fs::write(
        state_dir.join("config.json"),
        serde_json::to_vec(&json!({
            "schema_version": 1,
            "repo_root": root,
        }))
        .unwrap(),
    )
    .unwrap();
    state_dir
}

pub(crate) fn write_managed_config(root: &Path, state: &Path, storage: &Path) {
    fs::write(
        state.join("config.json"),
        serde_json::to_vec(&json!({
            "schema_version": 2,
            "repo_root": root,
            "storage_root": storage,
        }))
        .unwrap(),
    )
    .unwrap();
}
