use std::path::Path;

use {
    crate::storage::locks::FixedControlError,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::errors::native,
    crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch,
    crate::storage::maintenance::lifecycle::ownership::EpochObservation,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

pub(in crate::storage::maintenance::lifecycle::ownership::automatic_direct) fn covered_epoch(
    database: &Path,
    manifest: &Path,
) -> Result<Option<(ReferenceDomain, ReferenceEpoch)>, FixedControlError> {
    let domain = ReferenceDomain::for_direct_paths(database, manifest).map_err(native)?;
    let epoch = match observe_reference_epoch(&domain).map_err(native)? {
        EpochObservation::Verified(epoch) => epoch,
        EpochObservation::Pending(_) => return Ok(None),
    };
    Ok((epoch.record.scope.kind == 2 && epoch.record.covered).then_some((domain, epoch)))
}
