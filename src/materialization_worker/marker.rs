use super::*;
pub(super) fn publication_marker(options: &MaterializeOptions) -> Result<Option<String>, String> {
    if crate::api::syntax_v6() {
        return syntax_marker(
            options
                .source_root
                .as_deref()
                .ok_or("syntax worker requires root")?,
        );
    }
    let path = if let Some(storage_root) = options.storage_root.as_ref() {
        ManagedLayout::new(storage_root).active_pointer_path()
    } else {
        options
            .manifest
            .clone()
            .ok_or_else(|| "materialization worker requires a manifest path".to_string())?
    };
    hash(&path, "publication marker")
}
pub(super) fn publication_marker_from_runtime(
    runtime: &RepoRuntime,
) -> Result<Option<String>, String> {
    if crate::api::syntax_v6() {
        return syntax_marker(&runtime.repo_root);
    }
    let path = runtime
        .storage_root
        .as_ref()
        .map(|root| ManagedLayout::new(root).active_pointer_path())
        .unwrap_or_else(|| runtime.manifest_path.clone());
    hash(&path, "reconciled publication marker")
}
pub(super) fn hash(path: &Path, description: &str) -> Result<Option<String>, String> {
    match sha256_file(path) {
        Ok(hash) => Ok(Some(hash)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "failed to hash {description} {}: {error}",
            path.display()
        )),
    }
}

fn syntax_marker(root: &Path) -> Result<Option<String>, String> {
    let dir = crate::api::syntax::checked_store(root).map_err(|e| e.message)?;
    hash(&dir.join("active"), "syntax publication")
}
