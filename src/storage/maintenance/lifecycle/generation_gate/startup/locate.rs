use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::path_identity;
use crate::storage::maintenance::collection::budget::CleanupMemory;

use crate::storage::maintenance::lifecycle::generation_gate::files::root::open_readonly;
use crate::storage::maintenance::lifecycle::generation_gate::gate::load::load_gate;
use crate::storage::maintenance::lifecycle::generation_gate::startup::guard::Location;

mod bootstrap;
mod path;

pub(super) fn locate(database: &Path) -> Result<Option<Location>, NativeError> {
    let parent_path = path::canonical_parent(database)?;
    let Some(generations) = parent_path.parent() else {
        return Ok(None);
    };
    let Some(managed) = generations.parent() else {
        return Ok(None);
    };
    let root = open_readonly(managed)?;
    let memory = CleanupMemory::new(64 * 1024)
        .map_err(|_| NativeError::InvalidInput("generation_startup_memory".into()))?;
    let Some(binding) = load_gate(&root, &memory, Some(managed))? else {
        bootstrap::require_open(&root, &parent_path, &memory)?;
        return Ok(None);
    };
    if path_identity(generations)? != binding.generations {
        return Ok(None);
    }
    let parent = path_identity(&parent_path)?;
    Ok(Some(Location {
        root,
        binding,
        parent_path,
        parent,
    }))
}
