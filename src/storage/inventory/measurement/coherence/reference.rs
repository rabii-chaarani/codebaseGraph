use crate::storage::inventory::MaintenanceTarget;
use {
    crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch,
    crate::storage::maintenance::lifecycle::ownership::EpochObservation,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

pub(super) fn domain(target: &MaintenanceTarget) -> Option<ReferenceDomain> {
    match (&target.direct_pair, &target.storage_root) {
        (Some(pair), _) => ReferenceDomain::for_direct_paths(&pair.database, &pair.manifest).ok(),
        (_, Some(storage)) => ReferenceDomain::for_managed_root(storage).ok(),
        _ => None,
    }
}

pub(super) fn verified(domain: Option<&ReferenceDomain>) -> Option<ReferenceEpoch> {
    match observe_reference_epoch(domain?).ok()? {
        EpochObservation::Verified(epoch) => Some(epoch),
        _ => None,
    }
}
