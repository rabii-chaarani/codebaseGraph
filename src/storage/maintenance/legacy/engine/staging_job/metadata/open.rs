use super::super::super::{
    prepare_canonical, CleanupMemory, FixedControlError, MaintenanceTarget, ReferenceDomain,
    ReferenceEpoch,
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
pub(crate) use crate::storage::maintenance::lifecycle::admission::prepare_private_metadata_boxed as staging_metadata;
