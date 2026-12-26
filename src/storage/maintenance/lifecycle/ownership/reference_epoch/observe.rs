use crate::error::NativeError;
use crate::storage::locks::{try_open_existing_locked, LockMode};

use super::super::{pending_epoch, EpochObservation, ReferenceDomain, REFERENCE_ACTIVITY_FILE};
use super::read_reference_epoch;

mod witness;

/// Hold the activity lock through observation, then release it before returning.
pub(crate) fn observe_reference_epoch(
    domain: &ReferenceDomain,
) -> Result<EpochObservation, NativeError> {
    let root = &domain.artifact_root;
    let activity =
        match try_open_existing_locked(&root.join(REFERENCE_ACTIVITY_FILE), LockMode::Exclusive) {
            Ok(Some(guard)) => guard,
            Ok(None) => return Ok(pending_epoch("reference_activity_in_use")),
            Err(_) => return Ok(pending_epoch("reference_epoch_missing_or_unverifiable")),
        };
    let epoch = match read_reference_epoch(root) {
        Ok(epoch) => epoch,
        Err(_) => return Ok(pending_epoch("reference_epoch_missing_or_unverifiable")),
    };
    if !matches!(witness::current(domain, &epoch, &activity), Ok(true)) {
        return Ok(pending_epoch("reference_domain_unverified"));
    }
    Ok(EpochObservation::Verified(epoch))
}
