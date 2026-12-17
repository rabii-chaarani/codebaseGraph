use std::path::{Path, PathBuf};
pub(super) fn resolve(repository_root: &Path) -> Result<PathBuf, String> {
    let repository_root = repository_root
        .canonicalize()
        .map_err(|_| "the repository root could not be located".to_string())?;
    if !repository_root.is_dir() {
        return Err("the repository root is not a directory".to_string());
    }

    Ok(repository_root)
}
pub(super) fn initialize_memory(bundle_root: &Path) -> Result<(), String> {
    let bundle_root = bundle_root
        .canonicalize()
        .map_err(|_| "the default knowledge bundle could not be located".to_string())?;
    super::memory::initialize_memory_area(&bundle_root)
}
pub(super) fn knowledge(repository_root: &Path) -> Result<PathBuf, String> {
    let bundle_root = repository_root.join(super::DEFAULT_BUNDLE_PATH);
    if !bundle_root.is_dir() || !bundle_root.join("index.md").is_file() {
        return Err(
            "the repository does not contain knowledge/index.md; run k-wiki install first"
                .to_string(),
        );
    }
    let bundle_root = bundle_root
        .canonicalize()
        .map_err(|_| "the repository knowledge bundle could not be located".to_string())?;
    if !bundle_root.starts_with(repository_root) {
        return Err(
            "the repository knowledge bundle must remain within the repository root".to_string(),
        );
    }
    Ok(bundle_root)
}
