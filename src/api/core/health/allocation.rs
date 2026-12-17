use super::*;
pub(super) fn file_len(path: &Path) -> u64 {
    fs::symlink_metadata(path)
        .ok()
        .filter(|metadata| !metadata.file_type().is_symlink() && metadata.is_file())
        .map(|metadata| metadata.len())
        .unwrap_or(0)
}
#[cfg(unix)]
pub(super) fn allocated_or_len(path: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;

    fs::symlink_metadata(path)
        .ok()
        .filter(|metadata| !metadata.file_type().is_symlink() && metadata.is_file())
        .map(|metadata| {
            let allocated = metadata.blocks().saturating_mul(512);
            if allocated == 0 {
                metadata.len()
            } else {
                allocated
            }
        })
        .unwrap_or(0)
}

#[cfg(not(unix))]
pub(super) fn allocated_or_len(path: &Path) -> u64 {
    file_len(path)
}
