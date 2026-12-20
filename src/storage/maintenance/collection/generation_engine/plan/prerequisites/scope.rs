use crate::storage::{
    inventory::MaintenanceTarget,
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            admission::{prepare_canonical, PreparedPrivateMetadata, RootOriginBinding},
            ownership::{ReferenceDomain, ReferenceEpoch},
        },
    },
};

use super::metadata;

#[inline(never)]
pub(super) fn prepare_scope(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<Option<RootOriginBinding>, FixedControlError> {
    let canonical = match prepare_canonical(target, domain, expected, memory) {
        Ok(canonical) => canonical,
        Err(FixedControlError::Resource(error)) => return Err(FixedControlError::Resource(error)),
        Err(_) => return Ok(None),
    };
    let scope = canonical.origin_scope();
    drop(canonical);
    Ok(Some(scope))
}

pub(in crate::storage::maintenance::collection::generation_engine::plan) fn resolve(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<Option<(RootOriginBinding, MemoryBox<PreparedPrivateMetadata>)>, FixedControlError> {
    let Some(scope) = prepare_scope(target, domain, expected, memory)? else {
        return Ok(None);
    };
    let Some(metadata) = metadata::prepare_generation_metadata(target, &scope, memory)? else {
        return Ok(None);
    };
    Ok(Some((scope, metadata)))
}
