use std::path::{Path, PathBuf};

use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::admission::prepare_scoped_invalidation;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

use super::super::record::RemovalState;
use super::registry;

mod control;

pub(super) fn load(
    domain: &ReferenceDomain,
    state_root: Option<&Path>,
    memory: &CleanupMemory,
) -> Result<Option<PathBuf>, FixedControlError> {
    let epoch = prepare_scoped_invalidation(domain, memory)?;
    let reference = epoch.root_facts();
    let root = RootedDirectory::open_readonly_root(domain.artifact_root(), reference.0)?;

    let Some(controls) = control::load(&root, reference, memory)? else {
        return Ok(None);
    };
    let RemovalState::Removing(spec) = controls.transport.state else {
        return Ok(None);
    };
    let path = registry::path(domain, state_root, &spec)?;
    drop(controls.transport);
    drop(epoch);
    drop(root);
    Ok(Some(path))
}
