use crate::error::NativeError;
use crate::storage::layout::{generation::GenerationPaths, managed::ManagedLayout};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_generation_gate::files::generation::open_generation;
use crate::storage::maintenance_generation_gate::files::root::open_readonly;
use crate::storage::maintenance_generation_gate::names::component::fixed_id;

use super::{budget, published, GenerationDisposition};

pub(crate) fn observe_generation_disposition(
    layout: &ManagedLayout,
    paths: &GenerationPaths,
    memory: &CleanupMemory,
) -> Result<GenerationDisposition, NativeError> {
    let _floor = budget::reserve(memory)?;
    let root = open_readonly(layout.storage_root())?;
    let (id, len) = fixed_id(paths.generation_id())?;
    let directory = open_generation(&root, &id, len)?;
    Ok(published::observe(&root, &directory, &id, len, memory))
}
