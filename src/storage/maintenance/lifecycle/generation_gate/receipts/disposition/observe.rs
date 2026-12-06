use crate::error::NativeError;
use std::path::Path;

use crate::storage::layout::generation::GenerationPaths;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generation_gate::files::generation::open_generation;
use crate::storage::maintenance::lifecycle::generation_gate::files::root::open_readonly;
use crate::storage::maintenance::lifecycle::generation_gate::names::component::fixed_id;

use super::{budget, published, GenerationDisposition};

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
