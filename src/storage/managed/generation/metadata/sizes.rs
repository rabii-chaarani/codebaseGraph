use crate::error::NativeError;
use crate::storage::layout::{generation::GenerationPaths, sidecars::direct_bundle_paths};
use std::fs;

pub(super) fn generation_sizes(paths: &GenerationPaths) -> Result<FileSizeSummary, NativeError> {
    let paths = direct_bundle_paths(&paths.db_path())
        .into_iter()
        .chain(std::iter::once(paths.manifest_path()));
    let mut result = FileSizeSummary::default();
    for path in paths {
        if path.exists() {
            let metadata = fs::metadata(path)?;
            result.logical_size_bytes += metadata.len();
            #[cfg(unix)]
            let allocated = crate::storage::inventory::allocation(&metadata).unwrap_or(u64::MAX);
            #[cfg(not(unix))]
            let allocated = metadata.len();
            result.physical_size_bytes += allocated;
        }
    }
    Ok(result)
}

#[derive(Default)]
pub(super) struct FileSizeSummary {
    pub(super) logical_size_bytes: u64,
    pub(super) physical_size_bytes: u64,
}
