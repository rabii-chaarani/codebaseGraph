use crate::api::context::{resolve_runtime, RepoRuntime};
use crate::api::contracts::RepoSelector;
use crate::api::lifecycle::files::read_json_file;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn reject_state_dir_root(repo_root: &Path) -> Result<(), String> {
    if repo_root
        .components()
        .any(|component| component.as_os_str() == ".codebaseGraph")
    {
        Err(format!(
            "Repository root may not be inside a .codebaseGraph state directory: {}",
            repo_root.display()
        ))
    } else {
        Ok(())
    }
}

pub(crate) struct GraphStatePaths {
    pub(crate) repo_name: String,
    pub(crate) state_dir: PathBuf,
    pub(crate) db_path: PathBuf,
    pub(crate) manifest_path: PathBuf,
    pub(crate) config_path: PathBuf,
}

impl GraphStatePaths {
    pub(crate) fn derive(repo_root: &Path) -> Self {
        let repo_name = safe_name(
            repo_root
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("repository"),
        );
        let state_dir = repo_root.join(".codebaseGraph");
        Self {
            db_path: state_dir.join(format!("{repo_name}_graph.ldb")),
            manifest_path: state_dir.join("manifest.json"),
            config_path: state_dir.join("config.json"),
            state_dir,
            repo_name,
        }
    }
}

pub(crate) fn safe_name(value: &str) -> String {
    let normalized: String = value
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = normalized.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        "repository".to_string()
    } else {
        trimmed.to_string()
    }
}

pub(super) fn managed_install_exists(paths: &GraphStatePaths) -> bool {
    paths.config_path.exists() && paths.state_dir.join("storage").join("active.json").exists()
}

pub(super) fn resolved_install_runtime(repo_root: &Path) -> Result<RepoRuntime, String> {
    resolve_runtime(&RepoSelector {
        repo_root: Some(repo_root.to_path_buf()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    })
}

pub(super) fn active_generation_id(paths: &GraphStatePaths) -> Option<String> {
    let path = paths.state_dir.join("storage").join("active.json");
    let value = read_json_file(&path).ok()?;
    value
        .get("generation_id")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

pub(super) fn active_db_path(paths: &GraphStatePaths) -> PathBuf {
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

pub(super) fn active_manifest_path(paths: &GraphStatePaths) -> PathBuf {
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

pub(super) fn remove_exact_path(path: &Path) -> std::io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    remove_exact_path_with_metadata(path, &metadata)
}

pub(super) fn remove_partial_state_tree(repo_root: &Path, state_dir: &Path) -> std::io::Result<()> {
    validate_state_dir_path(repo_root, state_dir)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    remove_exact_path(state_dir)
}

fn validate_state_dir_path(repo_root: &Path, state_dir: &Path) -> Result<(), String> {
    let expected = repo_root.join(".codebaseGraph");
    if canonical_or_self(state_dir) != canonical_or_self(&expected) {
        return Err(format!(
            "refusing to remove unexpected state directory {}; expected {}",
            state_dir.display(),
            expected.display()
        ));
    }
    Ok(())
}

fn remove_exact_path_with_metadata(path: &Path, metadata: &fs::Metadata) -> std::io::Result<()> {
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("refusing to remove symlink {}", path.display()),
        ));
    }
    if file_type.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let child = entry.path();
            let child_metadata = fs::symlink_metadata(&child)?;
            remove_exact_path_with_metadata(&child, &child_metadata)?;
        }
        fs::remove_dir(path)
    } else {
        fs::remove_file(path)
    }
}

pub(super) fn canonical_or_self(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
