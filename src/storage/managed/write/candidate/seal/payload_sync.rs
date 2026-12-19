mod file;

use self::file::sync_candidate_payload;
use crate::error::NativeError;
use crate::storage::atomic::sync_dir;
use crate::storage::containment::ensure_registry_empty;
use crate::storage::layout::{generation::GenerationPaths, sidecars::direct_bundle_paths};
use crate::storage::managed::generation::bundle::{
    ensure_directory_without_symlinks, validate_candidate_generation,
};

pub(super) fn sync_candidate_payloads(
    paths: &GenerationPaths,
    phase_root: &std::path::Path,
) -> Result<(), NativeError> {
    ensure_registry_empty(phase_root).map_err(NativeError::InvalidInput)?;
    ensure_directory_without_symlinks(paths.root())?;
    let payloads = direct_bundle_paths(&paths.db_path())
        .into_iter()
        .chain(std::iter::once(paths.manifest_path()));
    for path in payloads {
        sync_candidate_payload(&path, paths.root())?;
    }
    sync_dir(paths.root())?;
    validate_candidate_generation(paths)
}
