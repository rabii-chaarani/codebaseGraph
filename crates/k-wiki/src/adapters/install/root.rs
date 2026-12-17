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
