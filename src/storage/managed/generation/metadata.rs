#[cfg(test)]
mod prepared;
#[cfg(test)]
mod sizes;

#[cfg(test)]
pub(in crate::storage::managed) use self::prepared::write_generation_metadata_with_stats;

use super::{GenerationMetadata, MANAGED_SCHEMA_VERSION};
use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;
use std::fs;

pub(in crate::storage::managed) fn read_generation_metadata(
    paths: &GenerationPaths,
) -> Result<GenerationMetadata, NativeError> {
    let text = fs::read_to_string(paths.metadata_path())?;
    let metadata: GenerationMetadata = serde_json::from_str(&text)?;
    if metadata.schema_version != MANAGED_SCHEMA_VERSION
        || metadata.generation_id != paths.generation_id()
    {
        return Err(NativeError::InvalidInput(format!(
            "generation metadata does not match {}",
            paths.root().display()
        )));
    }
    Ok(metadata)
}
