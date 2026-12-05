use crate::storage::{
    locks::FixedControlError,
    maintenance_ownership::{
        automatic_direct::errors::native, observe_reference_epoch, DirectLayout, EpochObservation,
        ReferenceDomain, ReferenceEpoch,
    },
};

pub(in crate::storage::maintenance_ownership::automatic_direct) fn covered_epoch(
    layout: &DirectLayout,
) -> Result<Option<(ReferenceDomain, ReferenceEpoch)>, FixedControlError> {
    let domain = ReferenceDomain::direct(layout).map_err(native)?;
    let epoch = match observe_reference_epoch(&domain).map_err(native)? {
        EpochObservation::Verified(epoch) => epoch,
        EpochObservation::Pending(_) => return Ok(None),
    };
    Ok((epoch.record.scope.kind == 2 && epoch.record.covered).then_some((domain, epoch)))
}
