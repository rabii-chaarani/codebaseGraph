use crate::error::NativeError;
use crate::storage::locks::{open_locked, LockMode};

use super::super::super::{
    invalid, ArtifactUseLease, ReferenceDomain, REFERENCE_ACTIVITY_FILE, REFERENCE_SERIAL_FILE,
};

mod record;
mod write;

pub(super) fn create(
    domain: &ReferenceDomain,
    root_use: &ArtifactUseLease,
    use_incarnation: [u8; 32],
) -> Result<(), NativeError> {
    let mut incarnation = [0; 32];
    getrandom::fill(&mut incarnation)
        .map_err(|_| invalid("reference_epoch_entropy_unavailable"))?;
    let root = &domain.artifact_root;
    let activity = open_locked(root.join(REFERENCE_ACTIVITY_FILE), LockMode::Exclusive)?;
    let serial = open_locked(root.join(REFERENCE_SERIAL_FILE), LockMode::Exclusive)?;
    let record = record::first(
        domain,
        root_use,
        use_incarnation,
        incarnation,
        &activity,
        &serial,
    )?;
    write::persist(root, &record)
}
