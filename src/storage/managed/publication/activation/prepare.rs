use crate::error::NativeError;
use crate::storage::atomic::{sync_dir, write_json_atomically};
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::managed::generation::{
    bundle::validate_ready_generation, metadata::read_generation_metadata, unix_time_ms,
    ActiveGeneration, MANAGED_SCHEMA_VERSION,
};
use std::fs;

pub(super) fn prepare_pointer(
    published: &GenerationPaths,
) -> Result<ActiveGeneration, NativeError> {
    validate_ready_generation(published)?;
    let mut metadata = read_generation_metadata(published)?;
    let now_ms = unix_time_ms();
    metadata.published_at_ms = now_ms;
    write_json_atomically(&published.metadata_path(), &metadata)?;
    fs::write(published.ready_path(), format!("{now_ms}\n"))?;
    sync_dir(published.root())?;

    Ok(ActiveGeneration {
        schema_version: MANAGED_SCHEMA_VERSION,
        generation_id: published.generation_id().to_string(),
        published_at: format!("unix:{now_ms}"),
        activated_at_ms: now_ms,
    })
}
