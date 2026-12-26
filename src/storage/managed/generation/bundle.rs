mod paths;
mod ready;
mod search;
mod tree;

pub(in crate::storage::managed) use self::ready::validate_ready_generation;
pub(in crate::storage::managed) use self::tree::ensure_directory_without_symlinks;

use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;

pub(in crate::storage::managed) fn validate_candidate_generation(
    paths: &GenerationPaths,
) -> Result<(), NativeError> {
    paths::ensure_regular_file(&paths.db_path())?;
    paths::ensure_regular_file(&paths.manifest_path())?;
    ensure_directory_without_symlinks(paths.root())?;
    search::validate_manifest(paths)
}
