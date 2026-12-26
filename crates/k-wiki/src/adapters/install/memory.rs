use super::*;
pub(super) fn initialize_memory_area(bundle_root: &Path) -> Result<(), String> {
    let memory_root = directory::ensure(bundle_root, "memory", "memory area", "knowledge bundle")?;
    let index_path = bundle_root.join(DEFAULT_MEMORY_INDEX_PATH);
    match std::fs::symlink_metadata(&index_path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err("the default memory index is not a regular file".to_string());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            write_atomically(&index_path, DEFAULT_MEMORY_INDEX_CONTENT)
                .map_err(|_| "the default memory index could not be created".to_string())?;
        }
        Err(_) => return Err("the default memory index could not be inspected".to_string()),
    }

    section::initialize(&memory_root)
}
