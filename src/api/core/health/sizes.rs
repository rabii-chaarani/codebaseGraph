use super::allocation::*;
use super::*;
pub(super) fn physical_database_bytes(runtime: &RepoRuntime) -> u64 {
    if let Some(active_read) = runtime.active_read.as_ref() {
        return active_read.physical_size_bytes;
    }
    physical_bundle_bytes(&runtime.db_path, &runtime.manifest_path)
}

pub(super) fn logical_database_bytes(runtime: &RepoRuntime) -> u64 {
    if let Some(active_read) = runtime.active_read.as_ref() {
        active_read.logical_size_bytes
    } else {
        logical_bundle_bytes(&runtime.db_path, &runtime.manifest_path)
    }
}
fn physical_bundle_bytes(db_path: &Path, manifest_path: &Path) -> u64 {
    bundle_paths(db_path, manifest_path)
        .into_iter()
        .map(|path| allocated_or_len(&path))
        .sum()
}

fn logical_bundle_bytes(db_path: &Path, manifest_path: &Path) -> u64 {
    bundle_paths(db_path, manifest_path)
        .into_iter()
        .map(|path| file_len(&path))
        .sum()
}

fn bundle_paths(db_path: &Path, manifest_path: &Path) -> Vec<std::path::PathBuf> {
    let mut paths = direct_bundle_paths(db_path);
    paths.push(manifest_path.to_path_buf());
    paths
}
