use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::inspection::projection::project_binding;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

use super::boxes::boxed_generation_binding;
use super::failure::PreparationError;
use super::target::Preparation;

use super::{domain, memory};

#[inline(never)]
pub(in crate::storage::maintenance::lifecycle::generations) fn common(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<Preparation, PreparationError> {
    if target.direct_pair.is_some() {
        return Err(PreparationError::DirectTarget);
    }
    let projected =
        project_binding(target, memory).map_err(|_| PreparationError::ConfigurationChanged)?;
    if projected.direct.is_some() {
        return Err(PreparationError::DirectTarget);
    }
    let storage = &projected.storage;
    let floor = memory::reserve(memory)?;
    let layout = domain::verify(storage, domain)?;
    let binding = boxed_generation_binding(target, memory)?;
    Ok(Preparation {
        artifacts: layout.artifacts_root(),
        storage: layout.into_storage_root(),
        binding,
        floor,
    })
}
