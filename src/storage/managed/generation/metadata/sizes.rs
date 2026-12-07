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
            result.physical_size_bytes += allocated_size(&metadata);
        }
    }
    Ok(result)
}

#[derive(Default)]
pub(super) struct FileSizeSummary {
    pub(super) logical_size_bytes: u64,
    pub(super) physical_size_bytes: u64,
}

#[cfg(unix)]
fn allocated_size(metadata: &fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    metadata.blocks().saturating_mul(512)
}

#[cfg(not(unix))]
fn allocated_size(metadata: &fs::Metadata) -> u64 {
    metadata.len()
}
