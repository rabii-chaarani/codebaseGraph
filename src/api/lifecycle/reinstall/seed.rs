use super::*;
pub(super) fn write(paths: &GraphStatePaths, previous: Option<&[u8]>) -> Result<(), String> {
    // `reinstall_state` moves the old .codebaseGraph directory
    // away before activation. Seed the replacement config with
    // its ownership metadata so setup can transactionally remove
    // deselected hook clients (and still preserve `none`).
    if let Some(previous) = previous {
        if let Some(parent) = paths.config_path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                format!(
                    "failed to recreate setup config directory {}: {error}",
                    parent.display()
                )
            })?;
        }
        write_bytes_atomically(&paths.config_path, previous).map_err(|error| {
            format!(
                "failed to seed replacement setup config {}: {error}",
                paths.config_path.display()
            )
        })?;
    }
    Ok(())
}
