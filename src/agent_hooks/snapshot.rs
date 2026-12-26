use super::*;
pub(super) fn snapshot_file(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("failed to snapshot {}: {error}", path.display())),
    }
}

pub(super) fn restore_file(path: &Path, previous: Option<&[u8]>) -> Result<(), String> {
    match previous {
        Some(bytes) => write_bytes_atomically(path, bytes)
            .map_err(|error| format!("failed to restore {}: {error}", path.display())),
        None if path.exists() => fs::remove_file(path).map_err(|error| {
            format!(
                "failed to remove {} during rollback: {error}",
                path.display()
            )
        }),
        None => Ok(()),
    }
}
