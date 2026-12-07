use super::{paths::ensure_regular_file, validate_candidate_generation};
use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::managed::generation::{
    errors::ManagedValidationError, metadata::read_generation_metadata,
};

pub(in crate::storage::managed) fn validate_ready_generation(
    paths: &GenerationPaths,
) -> Result<(), NativeError> {
    validate_candidate_generation(paths)?;
    if !paths.ready_path().exists() {
        return Err(NativeError::InvalidInput(
            ManagedValidationError::MissingReady(paths.ready_path()).to_string(),
        ));
    }
    ensure_regular_file(&paths.ready_path())?;
    read_generation_metadata(paths)?;
    Ok(())
}
