use super::{budget, published, GenerationDisposition};
use crate::{
    error::NativeError,
    storage::{
        layout::generation::GenerationPaths,
        maintenance::{
            collection::budget::CleanupMemory,
            lifecycle::generation_gate::{
                files::{generation::open_generation, root::open_readonly},
                names::component::fixed_id,
            },
        },
    },
};
use std::path::Path;

pub(crate) fn observe_generation_disposition(
    storage_root: &Path,
    paths: &GenerationPaths,
    memory: &CleanupMemory,
) -> Result<GenerationDisposition, NativeError> {
    let _floor = budget::reserve(memory)?;
    let root = open_readonly(storage_root)?;
    let (id, len) = fixed_id(paths.generation_id())?;
    let directory = open_generation(&root, &id, len)?;
    Ok(published::observe(&root, &directory, &id, len, memory))
}
