use super::*;
pub(super) fn publication_marker(options: &MaterializeOptions) -> Result<Option<String>, String> {
    syntax_marker(
        options
            .source_root
            .as_deref()
            .ok_or("syntax worker requires root")?,
    )
}
pub(super) fn publication_marker_from_runtime(
    runtime: &RepoRuntime,
) -> Result<Option<String>, String> {
    syntax_marker(&runtime.repo_root)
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
