use super::sizes::generation_sizes;
use crate::error::NativeError;
use crate::storage::atomic::{sync_dir, write_json_atomically};
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::managed::generation::bundle::validate_candidate_generation;
use crate::storage::managed::generation::{
    unix_time_ms, GenerationMetadata, MANAGED_SCHEMA_VERSION,
};

pub(in crate::storage::managed) fn write_generation_metadata_with_stats(
    paths: &GenerationPaths,
    base_generation_id: Option<String>,
    node_count: usize,
    edge_count: usize,
) -> Result<GenerationMetadata, NativeError> {
    validate_candidate_generation(paths)?;
    let sizes = generation_sizes(paths)?;
    let metadata = GenerationMetadata {
        schema_version: MANAGED_SCHEMA_VERSION,
        generation_id: paths.generation_id().to_string(),
        created_at_ms: unix_time_ms(),
        published_at_ms: 0,
        base_generation_id,
        logical_size_bytes: sizes.logical_size_bytes,
        physical_size_bytes: sizes.physical_size_bytes,
        node_count,
        edge_count,
    };
    write_json_atomically(&paths.metadata_path(), &metadata)?;
    sync_dir(paths.root())?;
    Ok(metadata)
}
