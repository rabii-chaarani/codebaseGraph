use super::*;
fn initialize_memory_section(
    memory_root: &Path,
    section: &str,
    content: &str,
) -> Result<(), String> {
    let section_root = directory::ensure(
        memory_root,
        section,
        &format!("{section} memory section"),
        "memory area",
    )?;
    let index_path = section_root.join("index.md");
    match std::fs::symlink_metadata(&index_path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => Err(format!(
            "the default {section} memory section index is not a regular file"
        )),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            write_atomically(&index_path, content)
                .map(|_| ())
                .map_err(|_| format!("the default {section} memory section could not be indexed"))
        }
        Err(_) => Err(format!(
            "the default {section} memory section index could not be inspected"
        )),
    }
}
pub(super) fn initialize(memory_root: &Path) -> Result<(), String> {
    for (section, content) in DEFAULT_MEMORY_SECTIONS {
        initialize_memory_section(memory_root, section, content)?;
    }
    Ok(())
}
