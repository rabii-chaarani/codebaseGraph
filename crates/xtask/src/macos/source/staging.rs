use std::{fs, path::Path};
pub(in crate::macos) fn ensure_fresh_root(root: &Path) -> Result<(), String> {
    match fs::symlink_metadata(root) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => Err(format!(
            "OpenSSL staging root is not a real directory: {}",
            root.display()
        )),
        Ok(_) => empty(root),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => fs::create_dir_all(root)
            .map_err(|error| {
                format!(
                    "failed to create OpenSSL staging root {}: {error}",
                    root.display()
                )
            }),
        Err(error) => Err(format!(
            "failed to inspect OpenSSL staging root {}: {error}",
            root.display()
        )),
    }
}
fn empty(root: &Path) -> Result<(), String> {
    if fs::read_dir(root)
        .map_err(|error| format!("failed to inspect OpenSSL staging root: {error}"))?
        .next()
        .is_some()
    {
        return Err(format!(
            "OpenSSL staging root is not fresh and empty: {}",
            root.display()
        ));
    }
    Ok(())
}
