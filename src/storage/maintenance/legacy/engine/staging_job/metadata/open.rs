use super::super::super::{
    prepare_canonical, CleanupMemory, FixedControlError, MaintenanceTarget, MemoryBox,
    ReferenceDomain, ReferenceEpoch,
};

#[inline(never)]
pub(crate) fn staging_origin(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<crate::storage::maintenance::lifecycle::admission::RootOriginBinding, FixedControlError>
{
    let canonical = prepare_canonical(target, domain, expected, memory)?;
    Ok(canonical.origin_scope())
}
#[inline(never)]
pub(crate) fn staging_metadata(
    target: &MaintenanceTarget,
    scope: &crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<
    MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
    FixedControlError,
> {
    crate::storage::maintenance::lifecycle::admission::prepare_private_metadata_boxed(
        target, scope, memory,
    )
}
