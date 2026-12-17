use super::*;
pub(in crate::api::lifecycle) fn snapshot_file(path: &Path) -> Result<Option<Vec<u8>>, String> {
    if !path.exists() {
        return Ok(None);
    }
    fs::read(path)
        .map(Some)
        .map_err(|error| format!("failed to snapshot {}: {error}", path.display()))
}

pub(in crate::api::lifecycle) fn restore_file(
    path: &Path,
    previous: Option<&[u8]>,
) -> Result<(), String> {
    match previous {
        Some(previous) => write_bytes_atomically(path, previous)
            .map_err(|error| format!("failed to restore {}: {error}", path.display())),
        None => {
            if path.exists() {
                fs::remove_file(path)
                    .map_err(|error| format!("failed to remove {}: {error}", path.display()))?;
            }
            Ok(())
        }
    }
}
