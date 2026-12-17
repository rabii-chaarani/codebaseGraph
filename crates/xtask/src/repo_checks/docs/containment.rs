use std::path::Path;
pub(super) fn check(repository_root: &Path, path: &Path) -> Result<bool, String> {
    let docs = repository_root.join("docs");
    let real_docs = docs.canonicalize().map_err(|error| {
        format!(
            "cannot resolve literal docs directory {}: {error}; no exception is granted",
            docs.display()
        )
    })?;
    if real_docs.parent() != Some(repository_root) {
        return Err(format!(
            "docs directory {} does not resolve to the repository's literal docs directory; no exception is granted",
            docs.display()
        ));
    }
    let real_candidate = path.canonicalize().map_err(|error| {
        format!(
            "cannot resolve docs Python exception path {}: {error}; no exception is granted",
            path.display()
        )
    })?;
    if real_candidate.strip_prefix(&real_docs).is_err() {
        return Err(format!(
            "docs Python exception path {} resolves outside literal docs; no exception is granted",
            path.display()
        ));
    }

    Ok(true)
}
